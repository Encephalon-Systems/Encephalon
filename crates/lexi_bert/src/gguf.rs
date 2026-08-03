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
use candle_transformers::models::quantized_llama::ModelWeights;
use tokenizers::Tokenizer;

use crate::model::LanguageModel;

/// Kept small on purpose: a reply longer than this is drifting, and TinyLlama
/// drifts fast.
const MAX_NEW_TOKENS: usize = 60;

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

pub struct GgufModel {
    model: std::cell::RefCell<ModelWeights>,
    tokenizer: Tokenizer,
    device: Device,
    name: String,
}

impl GgufModel {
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
        let model = ModelWeights::from_gguf(content, &mut file, &device)
            .map_err(|e| e.to_string())?;
        let tokenizer = Tokenizer::from_file(&tok).map_err(|e| e.to_string())?;
        Ok(Self {
            model: std::cell::RefCell::new(model),
            tokenizer,
            device,
            // Named for what was actually loaded, so a report can never
            // attribute one model's numbers to another.
            name: format!(
                "{} (GGUF, candle)",
                dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
            ),
        })
    }

    /// TinyLlama's chat template. Getting this wrong does not error — it just
    /// makes the model behave like a text completer, which is the usual reason
    /// a small chat model "does not work".
    fn prompt_with_facts(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
    ) -> String {
        let mut p = self.prompt(history, user);
        // Splice the fact block into the SYSTEM turn. Stating a fact outright
        // is what makes a small model use it; leaving it buried in replayed
        // dialogue does not — see crate::recall for the session that proved it.
        if !facts.is_empty() {
            if let Some(i) = p.find("</s>") {
                p.insert_str(i, facts);
            }
        }
        p
    }

    /// Reply, given both the recent transcript and the facts read out of
    /// persistent memory.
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
        let prompt = self.prompt_with_facts(history, user, facts);
        let raw = self.generate(&prompt, seed, temperature)?;
        Ok(clean(&raw))
    }

    fn prompt(&self, history: &[(String, String)], user: &str) -> String {
        // TinyLlama treats a chatty system prompt as CONTENT and starts
        // writing letters — real sessions produced "Dear Lexi, I am excited to
        // assist you today". Naming the assistant in the prompt was the cause:
        // the model echoed the name back as a salutation. Keep it impersonal
        // and explicitly forbid the letter shape.
        let mut p = String::from(
            "<|system|>\nAnswer the user directly in one or two short sentences. \
             Do not write letters, salutations, sign-offs, or lists.</s>\n",
        );
        // A little history so it is a conversation and not a series of
        // unrelated answers. Bounded, because context costs time on CPU.
        for (u, a) in history.iter().rev().take(3).rev() {
            p.push_str(&format!("<|user|>\n{u}</s>\n<|assistant|>\n{a}</s>\n"));
        }
        p.push_str(&format!("<|user|>\n{user}</s>\n<|assistant|>\n"));
        p
    }

    /// Generate a continuation. Returns the raw text, untrimmed.
    fn generate(&self, prompt: &str, seed: u64, temperature: f64) -> Result<String, String> {
        let encoding = self.tokenizer.encode(prompt, true).map_err(|e| e.to_string())?;
        let mut tokens: Vec<u32> = encoding.get_ids().to_vec();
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

        for step in 0..MAX_NEW_TOKENS {
            // First pass feeds the whole prompt; afterwards one token at a
            // time, with the KV cache carried by `index_pos`.
            let (context, start) = if step == 0 {
                (tokens.as_slice(), 0)
            } else {
                (&tokens[tokens.len() - 1..], index_pos)
            };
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
            index_pos += context.len();

            let next = logits_processor.sample(&logits).map_err(|e| e.to_string())?;
            if next == eos {
                break;
            }
            tokens.push(next);
            out_tokens.push(next);
        }

        self.tokenizer
            .decode(&out_tokens, true)
            .map_err(|e| e.to_string())
    }

    /// Propose a reply to `user`, given the conversation so far.
    pub fn reply(
        &self,
        history: &[(String, String)],
        user: &str,
        seed: u64,
    ) -> Result<String, String> {
        let prompt = self.prompt(history, user);
        let raw = self.generate(&prompt, seed, 0.7)?;
        Ok(clean(&raw))
    }
}

/// Trim a small chat model's usual debris: leaked role tags, and a trailing
/// half-finished sentence. Keeping a dangling clause would make the engine
/// reject a reply the model had essentially got right.
fn clean(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for tag in ["<|user|>", "<|assistant|>", "<|system|>", "</s>"] {
        if let Some(i) = s.find(tag) {
            s.truncate(i);
        }
    }
    // First paragraph only. A reply is a reply, not correspondence — TinyLlama
    // reliably continues into a second paragraph that restarts as a letter.
    if let Some(i) = s.find("\n\n") {
        s.truncate(i);
    }
    // Strip a leading salutation ("Dear Lexi," / "Lexi, a concise assistant,")
    // — the model addressing itself, which is never part of the answer.
    let lowered = s.to_lowercase();
    if lowered.starts_with("dear ") || lowered.starts_with("lexi,") || lowered.starts_with("hi lexi") {
        // The LAST comma of the opening sentence, not the first: a salutation
        // is often two clauses ("Lexi, a concise assistant,") and cutting at
        // the first comma leaves the apposition behind.
        let first_sentence_end = s.find('.').unwrap_or(s.len());
        if let Some(i) = s[..first_sentence_end].rfind(',') {
            s = s[i + 1..].to_string();
        }
    }
    let s = s.trim();
    // Keep whole sentences only.
    match s.rfind(['.', '!', '?']) {
        Some(i) => s[..=i].trim().to_string(),
        None => s.to_string(),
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

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn cleaning_strips_role_tags_and_partial_sentences() {
        assert_eq!(clean("Hello there. And then<|user|> more"), "Hello there.");
        assert_eq!(clean("  A full reply.  "), "A full reply.");
        // Only the first paragraph survives; the letter that follows does not.
        assert_eq!(clean("An answer. \n\nDear Lexi,\n\nI am excited."), "An answer.");
        // A salutation the model addressed to itself is not part of the answer.
        assert_eq!(clean("Lexi, a concise assistant, is here."), "is here.");
        assert_eq!(clean("No terminator here"), "No terminator here");
        // The trailing clause has no terminator, so it is dropped entirely —
        // keeping "Three but unfinis" would hand the engine a fragment to
        // reject for a reason the model never committed.
        assert_eq!(clean("One. Two. Three but unfinis"), "One. Two.");
    }
}
