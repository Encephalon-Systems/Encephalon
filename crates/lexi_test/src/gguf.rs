//! A GGUF decoder model — so it can actually hold a conversation.
//!
//! DistilBERT could score a sentence and fill a blank and nothing else: an
//! encoder has no way to produce continuations. Replies therefore came from the
//! engine's skeleton sampler, which is grammatical and topical but means
//! nothing. This is the model that fixes that.
//!
//! Loaded from a quantized GGUF (~670MB at Q4_K_M rather than 2.2GB of f32),
//! which candle reads directly. Any Llama-family GGUF works — the type is
//! named for the FORMAT rather than for TinyLlama, because the same loader now
//! has to serve whatever is in `weights/`.
//!
//! The architecture the crate is really testing:
//!
//!   TinyLlama proposes  ->  the ENGINE validates  ->  reply, or ask again
//!
//! The model supplies meaning, which no rule engine can; the engine supplies a
//! grammatical guarantee, which no 1.1B model can. Each turn reports how many
//! proposals the engine refused, because that number is the experiment.

use std::path::Path;

use candle_core::quantized::gguf_file;
use candle_core::{Device, Tensor};
use candle_transformers::generation::LogitsProcessor;
use candle_transformers::models::{quantized_llama, quantized_qwen2};

use crate::gptneox;
use tokenizers::Tokenizer;

use crate::chat::{self, Template};
use crate::model::LanguageModel;

/// Kept small on purpose: a reply longer than this is drifting, and TinyLlama
/// drifts fast.
const MAX_NEW_TOKENS: usize = 60;

/// R1 distills reason inside a `<think>` block BEFORE answering, and
/// `chat::clean` returns nothing when that block is opened and never closed —
/// correctly, since an unfinished thought is not a reply. At 60 tokens the
/// block never closed and every DeepSeek turn came back "(nothing generated)".
/// Reasoning needs room.
const MAX_NEW_TOKENS_REASONING: usize = 384;
/// After [`chat::FORCED_CLOSE`] is injected, how far to run for the reply.
const MAX_NEW_TOKENS_AFTER_CLOSE: usize = 128;

/// Sampling temperature for ordinary replies.
///
/// 0.3, from examples/temperature.rs rather than from taste:
///
/// ```text
/// temp   consistency   contradictions
/// 0.0          1.000                3
/// 0.3          0.369                4
/// 0.7          0.200                3
/// ```
///
/// The finding that matters is the SECOND column: temperature barely moves
/// factual accuracy. Greedy decoding repeats itself perfectly and is wrong
/// just as often, because it commits to its single most likely continuation
/// and a confident fabrication is exactly that. So temperature is chosen for
/// consistency, not truth — 0.3 is far steadier than 0.7 without making every
/// reply identical — and the actual anti-hallucination work is done by
/// crate::grounding, which CHECKS claims against the taxonomy.
pub const DEFAULT_TEMPERATURE: f64 = 0.3;

/// A GGUF file states its own architecture, and the loaders are not
/// interchangeable: candle's `quantized_llama` looks for `llama.*` metadata
/// keys and a Qwen2 file has `qwen2.*`, which fails as
/// "cannot find llama.attention.head_count in metadata" — an error that names
/// a missing key rather than the actual problem, which is the wrong loader.
enum Weights {
    Llama(quantized_llama::ModelWeights),
    Qwen2(quantized_qwen2::ModelWeights),
    /// candle-transformers has no GPT-NeoX, so this one is ours —
    /// see `crate::gptneox`.
    GptNeoX(gptneox::ModelWeights),
}

impl Weights {
    fn forward(&mut self, x: &Tensor, index_pos: usize) -> candle_core::Result<Tensor> {
        match self {
            Weights::Llama(m) => m.forward(x, index_pos),
            Weights::Qwen2(m) => m.forward(x, index_pos),
            Weights::GptNeoX(m) => m.forward(x, index_pos),
        }
    }
}

pub struct GgufModel {
    model: std::cell::RefCell<Weights>,
    tokenizer: Tokenizer,
    device: Device,
    template: Template,
    architecture: String,
    name: String,
}

impl GgufModel {
    /// Which GGUF architecture this file declared, so a report can say which
    /// loader actually ran rather than leaving it to be inferred.
    pub fn architecture(&self) -> &str {
        &self.architecture
    }

    /// Load from a directory holding any `*.gguf` plus `tokenizer.json`.
    ///
    /// The filename is not fixed: a downloaded GGUF arrives called whatever the
    /// publisher called it, and requiring a rename is a papercut that turns
    /// into "why does my model not load".
    pub fn load(dir: &Path) -> Result<Self, String> {
        let gguf = std::fs::read_dir(dir)
            .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
            .flatten()
            .map(|f| f.path())
            .find(|p| {
                p.extension().map(|e| e == "gguf").unwrap_or(false)
                    && !p.to_string_lossy().ends_with(".part")
            })
            .ok_or_else(|| format!("no .gguf in {}", dir.display()))?;
        let tok = dir.join("tokenizer.json");
        if !tok.exists() {
            return Err(format!("no tokenizer at {}", tok.display()));
        }
        let mut file = std::fs::File::open(&gguf).map_err(|e| e.to_string())?;
        let content = gguf_file::Content::read(&mut file).map_err(|e| e.to_string())?;
        let device = Device::Cpu;

        // Dispatch on what the FILE says it is, rather than assuming Llama.
        let architecture = content
            .metadata
            .get("general.architecture")
            .and_then(|v| v.to_string().ok().cloned())
            .unwrap_or_else(|| "llama".to_string());
        let model = match architecture.as_str() {
            "qwen2" => quantized_qwen2::ModelWeights::from_gguf(content, &mut file, &device)
                .map(Weights::Qwen2)
                .map_err(|e| e.to_string())?,
            "llama" => quantized_llama::ModelWeights::from_gguf(content, &mut file, &device)
                .map(Weights::Llama)
                .map_err(|e| e.to_string())?,
            "gptneox" => gptneox::ModelWeights::from_gguf(content, &mut file, &device)
                .map(Weights::GptNeoX)
                .map_err(|e| e.to_string())?,
            other => {
                return Err(format!(
                    "GGUF architecture {other:?} is not supported here — this crate \
                     loads llama, qwen2 and gptneox"
                ))
            }
        };
        let tokenizer = Tokenizer::from_file(&tok).map_err(|e| e.to_string())?;
        let template = Template::detect(&tokenizer);
        Ok(Self {
            model: std::cell::RefCell::new(model),
            tokenizer,
            device,
            template,
            // Named for what was actually loaded, so a report can never
            // attribute one model's numbers to another.
            name: format!(
                "{} ({architecture} GGUF, candle)",
                dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
            ),
            architecture,
        })
    }

    /// Generate a continuation. Returns the raw text, untrimmed.
    /// Sample `budget` tokens, feeding the last `pending` of `tokens` first.
    ///
    /// Split out of `generate` because generation happens TWICE for a reasoning
    /// model: once for the thought, and again after the close tag is forced in.
    /// The two runs differ only in where they start, so they share this.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &self,
        model: &mut Weights,
        logits_processor: &mut LogitsProcessor,
        tokens: &mut Vec<u32>,
        out_tokens: &mut Vec<u32>,
        index_pos: &mut usize,
        pending: usize,
        budget: usize,
        eos: u32,
    ) -> Result<(), String> {
        let mut first = true;
        for _ in 0..budget {
            // The first pass feeds everything not yet seen; afterwards one
            // token at a time, with the KV cache carried by `index_pos`.
            let take = if first { pending } else { 1 };
            let context = &tokens[tokens.len() - take..];
            let start = *index_pos;
            first = false;
            let input = Tensor::new(context, &self.device)
                .and_then(|t| t.reshape((1, context.len())))
                .map_err(|e| e.to_string())?;
            let logits = model.forward(&input, start).map_err(|e| e.to_string())?;
            let logits = logits
                .squeeze(0)
                .and_then(|l| l.to_dtype(candle_core::DType::F32))
                .map_err(|e| e.to_string())?;
            // The row for the LAST position is the next-token distribution.
            let logits = if logits.rank() == 2 {
                let n = logits.dim(0).map_err(|e| e.to_string())?;
                logits.get(n - 1).map_err(|e| e.to_string())?
            } else {
                logits
            };
            *index_pos += context.len();

            let next = logits_processor.sample(&logits).map_err(|e| e.to_string())?;
            if next == eos {
                break;
            }
            tokens.push(next);
            out_tokens.push(next);
        }
        Ok(())
    }

    fn generate(&self, prompt: &str, seed: u64, temperature: f64) -> Result<String, String> {
        let encoding = self.tokenizer.encode(prompt, true).map_err(|e| e.to_string())?;
        let mut tokens: Vec<u32> = encoding.get_ids().to_vec();
        if tokens.is_empty() {
            return Ok(String::new());
        }
        let mut model = self.model.borrow_mut();
        // At (or near) zero, sample deterministically — argmax. Passing a
        // temperature of 0.0 to a softmax is a division by zero, so the
        // greedy path has to be selected explicitly rather than approached.
        let mut logits_processor = if temperature <= f64::EPSILON {
            LogitsProcessor::new(seed, None, None)
        } else {
            LogitsProcessor::new(seed, Some(temperature), Some(0.9))
        };
        let eos = self.tokenizer.token_to_id("</s>").unwrap_or(2);

        let mut out_tokens: Vec<u32> = Vec::new();
        let mut index_pos = 0usize;
        let budget = match self.template {
            Template::DeepSeekR1 => MAX_NEW_TOKENS_REASONING,
            Template::Zephyr => MAX_NEW_TOKENS,
        };

        let pending = tokens.len();
        self.run(
            &mut model,
            &mut logits_processor,
            &mut tokens,
            &mut out_tokens,
            &mut index_pos,
            pending,
            budget,
            eos,
        )?;

        let mut text = self.tokenizer.decode(&out_tokens, true).map_err(|e| e.to_string())?;

        // Ran out of budget mid-thought: close it and let the model answer.
        // Without this the whole generation is chain-of-thought, `chat::clean`
        // rightly returns nothing, and the user sees an empty reply.
        if chat::thought_unfinished(&text) {
            let close = self
                .tokenizer
                .encode(chat::FORCED_CLOSE, false)
                .map_err(|e| e.to_string())?;
            let close = close.get_ids();
            if !close.is_empty() {
                tokens.extend_from_slice(close);
                out_tokens.extend_from_slice(close);
                let pending = close.len();
                self.run(
                    &mut model,
                    &mut logits_processor,
                    &mut tokens,
                    &mut out_tokens,
                    &mut index_pos,
                    pending,
                    MAX_NEW_TOKENS_AFTER_CLOSE,
                    eos,
                )?;
                text = self.tokenizer.decode(&out_tokens, true).map_err(|e| e.to_string())?;
            }
        }
        Ok(text)
    }

    /// Continue `prompt` directly — no chat template, no cleaning.
    ///
    /// `reply*` wrap the prompt in whatever template the tokenizer implies,
    /// which is right for an instruction-tuned model and wrong for a BASE one:
    /// Pythia has no chat format and answers a bare continuation. This is also
    /// what a correctness probe wants, since a template would sit between the
    /// weights and the text being judged.
    pub fn complete(&self, prompt: &str, seed: u64, temperature: f64) -> Result<String, String> {
        self.generate(prompt, seed, temperature)
    }

    /// Propose a reply to `user`, given the conversation so far.
    pub fn reply(
        &self,
        history: &[(String, String)],
        user: &str,
        seed: u64,
    ) -> Result<String, String> {
        self.reply_at(history, user, "", seed, DEFAULT_TEMPERATURE)
    }

    /// Reply, given the recent transcript AND the facts read out of persistent
    /// memory — stating a fact outright is what makes a small model use it.
    pub fn reply_with_facts(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
    ) -> Result<String, String> {
        self.reply_at(history, user, facts, seed, DEFAULT_TEMPERATURE)
    }

    /// Reply at an explicit temperature, so the effect of sampling on
    /// confabulation can be MEASURED rather than assumed. See
    /// examples/temperature.rs.
    pub fn reply_at(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
        temperature: f64,
    ) -> Result<String, String> {
        let prompt = self.template.prompt(history, user, facts);
        Ok(chat::clean(&self.generate(&prompt, seed, temperature)?))
    }
}


impl LanguageModel for GgufModel {
    fn name(&self) -> &str {
        &self.name
    }

    /// A decoder can rank fillers by continuing the prefix, but that is a slow
    /// way to answer a question an encoder answers in one pass. The harness
    /// only needs it to be honest, not fast.
    fn rank_fillers(
        &self,
        prefix: &str,
        suffix: &str,
        candidates: &[String],
    ) -> Vec<(String, f32)> {
        let mut scored: Vec<(String, f32)> = candidates
            .iter()
            .map(|c| {
                let sentence = crate::masked::fill_public(prefix, c, suffix);
                (c.clone(), self.score_sentence(&sentence))
            })
            .collect();
        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        scored
    }

    /// Mean per-token likelihood under the model.
    ///
    /// Fed one token at a time, carrying the KV cache. A single pass over the
    /// whole sequence does NOT work here: candle's quantized Llama returns
    /// logits for the LAST position only, so indexing earlier rows silently
    /// found nothing and every sentence scored exactly 0.00000 — which is how
    /// this was caught, since good and bad scored identically.
    fn score_sentence(&self, sentence: &str) -> f32 {
        let Ok(encoding) = self.tokenizer.encode(sentence, true) else {
            return 0.0;
        };
        let ids = encoding.get_ids();
        if ids.len() < 2 {
            return 0.0;
        }
        let mut model = self.model.borrow_mut();
        let mut total = 0.0f32;
        let mut counted = 0usize;

        for pos in 0..ids.len() - 1 {
            let Ok(input) = Tensor::new(&ids[pos..=pos], &self.device)
                .and_then(|t| t.reshape((1, 1)))
            else {
                return 0.0;
            };
            let Ok(logits) = model.forward(&input, pos) else { return 0.0 };
            let Ok(row) = logits
                .squeeze(0)
                .and_then(|l| if l.rank() == 2 { l.get(0) } else { Ok(l) })
                .and_then(|l| l.to_dtype(candle_core::DType::F32))
            else {
                return 0.0;
            };
            let Ok(lp) = candle_nn::ops::log_softmax(&row, candle_core::D::Minus1) else {
                return 0.0;
            };
            let Ok(v) = lp.to_vec1::<f32>() else { return 0.0 };
            if let Some(x) = v.get(ids[pos + 1] as usize) {
                total += *x;
                counted += 1;
            }
        }
        if counted == 0 {
            return 0.0;
        }
        (total / counted as f32).exp()
    }

    fn accepts(&self, sentence: &str) -> bool {
        // 0.003, from examples/calibrate.rs rather than from taste:
        //
        //   The dog barked at the cat.       0.0269   good
        //   A dog is a domesticated animal.  0.0166   good
        //   She wants to go home.            0.0107   good
        //   The dog eat the bone.            0.0062   BAD
        //   The child hit the ball.          0.0033   good
        //   She wants to goes home.          0.0019   BAD
        //   Him went to the store.           0.0016   BAD
        //   Colorless furiously the of and.  0.0002   BAD
        //
        // Note the OVERLAP: an ungrammatical sentence outscores a grammatical
        // one, so no threshold separates them cleanly. Perplexity is a weak
        // grammaticality signal — which is a finding, not a defect to tune
        // away, and the reason the engine is worth having alongside the model.
        self.score_sentence(sentence) > 0.003
    }
}

