//! GGUF on the GPU, via llama.cpp's Vulkan backend.
//!
//! # Why this exists beside the candle backends
//!
//! candle's GPU support is CUDA and Metal. On an AMD card it has no GPU path
//! at all, so `gguf.rs` and `safetensors.rs` run on the processor however
//! capable the hardware is. llama.cpp has a mature Vulkan backend, and Vulkan
//! is the one API that AMD, Intel and NVIDIA all speak.
//!
//! Measured on an RX 7600 XT (RADV) with DeepSeek-R1-Distill-Qwen-1.5B Q4_K_M,
//! 96 tokens greedy:
//!
//! ```text
//! n_gpu_layers=99   0.67s   142.9 tok/s
//! n_gpu_layers=0    5.02s    19.1 tok/s
//! ```
//!
//! 7.5x, which is worth a C++ build dependency. It is measured rather than
//! assumed because the last "obvious" performance question in this repo — does
//! lowering temperature reduce hallucination — came out the opposite way.
//!
//! # Why it is behind a feature
//!
//! Building it compiles llama.cpp from source (~2.5 minutes cold) and needs
//! Vulkan headers, a loader and SPIRV-Headers on the system. CI containers have
//! none of those, and the workspace gates on `cargo build --all-targets`, so
//! making this unconditional would break every machine without a GPU
//! toolchain. `--features vulkan` opts in.

use std::num::NonZeroU32;
use std::path::Path;

use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::{AddBos, LlamaModel};
use llama_cpp_2::sampling::LlamaSampler;

use crate::chat::{self, Template};
use crate::model::LanguageModel;

const CONTEXT_TOKENS: u32 = 4096;
const MAX_NEW_TOKENS: usize = 96;
/// Reasoning models open a `<think>` block before answering; `chat::clean`
/// discards it, but it has to CLOSE first or there is no reply to show.
const MAX_NEW_TOKENS_REASONING: usize = 512;
/// After [`chat::FORCED_CLOSE`] is injected, how far to run for the reply
/// itself. The prompt asks for one or two sentences, so this is generous.
const MAX_NEW_TOKENS_AFTER_CLOSE: usize = 128;

pub struct VulkanModel {
    /// The backend is a process-wide singleton in llama.cpp and must outlive
    /// every model built from it. Leaking one is the honest encoding of that:
    /// it is created once, never dropped, and the alternative is threading a
    /// lifetime through every caller for an object that is global anyway.
    backend: &'static LlamaBackend,
    model: LlamaModel,
    template: Template,
    name: String,
}

impl VulkanModel {
    /// Load the first `*.gguf` in `dir`, offloading every layer to the GPU.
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

        let backend: &'static LlamaBackend = Box::leak(Box::new(
            LlamaBackend::init().map_err(|e| format!("no Vulkan backend: {e}"))?,
        ));

        // 99 = "all of them". A model too large for VRAM will spill back to the
        // CPU per-layer rather than fail, which is the behaviour we want.
        let params = LlamaModelParams::default().with_n_gpu_layers(99);
        let model = LlamaModel::load_from_file(backend, &gguf, &params)
            .map_err(|e| format!("cannot load {}: {e}", gguf.display()))?;

        // The tokenizer lives inside the GGUF, so the template is detected from
        // a separate tokenizer.json when one is present and falls back to the
        // model's own name otherwise.
        let template = match tokenizers::Tokenizer::from_file(dir.join("tokenizer.json")) {
            Ok(t) => Template::detect(&t),
            Err(_) => {
                let n = dir.to_string_lossy().to_lowercase();
                if n.contains("deepseek") || n.contains("r1") {
                    Template::DeepSeekR1
                } else {
                    Template::Zephyr
                }
            }
        };

        Ok(Self {
            backend,
            model,
            template,
            name: format!(
                "{} (GGUF, llama.cpp + Vulkan)",
                dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
            ),
        })
    }

    fn budget(&self) -> usize {
        match self.template {
            Template::DeepSeekR1 => MAX_NEW_TOKENS_REASONING,
            Template::Zephyr => MAX_NEW_TOKENS,
        }
    }

    fn generate(&self, prompt: &str, seed: u64, temperature: f64) -> Result<String, String> {
        // A FRESH context per reply. It carries the KV cache, so reusing one
        // would make every reply continue the previous conversation's state —
        // the same trap the candle backends avoid with clear_kv_cache().
        let ctx_params =
            LlamaContextParams::default().with_n_ctx(NonZeroU32::new(CONTEXT_TOKENS));
        let mut ctx = self
            .model
            .new_context(self.backend, ctx_params)
            .map_err(|e| format!("cannot create a context: {e}"))?;

        let tokens = self
            .model
            .str_to_token(prompt, AddBos::Always)
            .map_err(|e| format!("cannot tokenize: {e}"))?;
        if tokens.is_empty() {
            return Ok(String::new());
        }

        let mut batch = LlamaBatch::new(CONTEXT_TOKENS as usize, 1);
        let last = tokens.len() - 1;
        for (i, t) in tokens.iter().enumerate() {
            batch
                .add(*t, i as i32, &[0], i == last)
                .map_err(|e| format!("batch: {e}"))?;
        }
        ctx.decode(&mut batch).map_err(|e| format!("decode: {e}"))?;

        let mut sampler = if temperature <= f64::EPSILON {
            LlamaSampler::chain_simple([LlamaSampler::greedy()])
        } else {
            LlamaSampler::chain_simple([
                LlamaSampler::temp(temperature as f32),
                LlamaSampler::top_p(0.9, 1),
                LlamaSampler::dist(seed as u32),
            ])
        };

        let mut out = String::new();
        let mut pos = tokens.len() as i32;
        // token_to_piece decodes incrementally, which matters: a multi-byte
        // character can span two tokens, and decoding each in isolation would
        // produce replacement characters mid-word.
        let mut decoder = encoding_rs::UTF_8.new_decoder();

        // One step of the loop, shared by the main run and the post-close run.
        // Returns false when the model emitted end-of-generation.
        let mut step = |ctx: &mut LlamaContext,
                        batch: &mut LlamaBatch,
                        sampler: &mut LlamaSampler,
                        out: &mut String,
                        pos: &mut i32|
         -> Result<bool, String> {
            let tok = sampler.sample(ctx, batch.n_tokens() - 1);
            if self.model.is_eog_token(tok) {
                return Ok(false);
            }
            out.push_str(
                &self
                    .model
                    .token_to_piece(tok, &mut decoder, false, None)
                    .unwrap_or_default(),
            );
            sampler.accept(tok);
            batch.clear();
            batch.add(tok, *pos, &[0], true).map_err(|e| format!("batch: {e}"))?;
            *pos += 1;
            Ok(ctx.decode(batch).is_ok())
        };

        for _ in 0..self.budget() {
            if !step(&mut ctx, &mut batch, &mut sampler, &mut out, &mut pos)? {
                break;
            }
        }

        // Ran out of budget mid-thought: close it and let the model answer.
        if chat::thought_unfinished(&out) {
            let close = self
                .model
                .str_to_token(chat::FORCED_CLOSE, AddBos::Never)
                .map_err(|e| format!("cannot tokenize the close tag: {e}"))?;
            out.push_str(chat::FORCED_CLOSE);
            batch.clear();
            let last_close = close.len().saturating_sub(1);
            for (i, t) in close.iter().enumerate() {
                batch
                    .add(*t, pos + i as i32, &[0], i == last_close)
                    .map_err(|e| format!("batch: {e}"))?;
            }
            pos += close.len() as i32;
            if ctx.decode(&mut batch).is_ok() {
                for _ in 0..MAX_NEW_TOKENS_AFTER_CLOSE {
                    if !step(&mut ctx, &mut batch, &mut sampler, &mut out, &mut pos)? {
                        break;
                    }
                }
            }
        }
        Ok(out)
    }

    /// The uncleaned generation, for `examples/probe_vulkan_raw.rs`. Diagnosing
    /// an empty reply needs to separate "generated nothing" from "generated
    /// only what `chat::clean` strips".
    pub fn raw_for_probe(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
    ) -> Result<String, String> {
        let prompt = self.template.prompt(history, user, facts);
        self.generate(&prompt, seed, crate::gguf::DEFAULT_TEMPERATURE)
    }

    pub fn reply_with_facts(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
    ) -> Result<String, String> {
        self.reply_at(history, user, facts, seed, crate::gguf::DEFAULT_TEMPERATURE)
    }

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

impl LanguageModel for VulkanModel {
    fn name(&self) -> &str {
        &self.name
    }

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

    /// Mean per-token likelihood, from one forward pass over the sentence.
    fn score_sentence(&self, sentence: &str) -> f32 {
        let Ok(tokens) = self.model.str_to_token(sentence, AddBos::Always) else {
            return 0.0;
        };
        if tokens.len() < 2 {
            return 0.0;
        }
        let ctx_params =
            LlamaContextParams::default().with_n_ctx(NonZeroU32::new(CONTEXT_TOKENS));
        let Ok(mut ctx) = self.model.new_context(self.backend, ctx_params) else {
            return 0.0;
        };
        let mut batch = LlamaBatch::new(CONTEXT_TOKENS as usize, 1);
        for (i, t) in tokens.iter().enumerate() {
            // Logits for EVERY position: scoring needs the distribution at each
            // step, not just the last.
            if batch.add(*t, i as i32, &[0], true).is_err() {
                return 0.0;
            }
        }
        if ctx.decode(&mut batch).is_err() {
            return 0.0;
        }

        let mut total = 0.0f32;
        let mut counted = 0usize;
        for pos in 0..tokens.len() - 1 {
            let logits = ctx.candidates_ith(pos as i32);
            let mut max = f32::NEG_INFINITY;
            let mut truth = f32::NEG_INFINITY;
            let want = tokens[pos + 1];
            let mut sum = 0.0f64;
            let collected: Vec<_> = logits.collect();
            for c in &collected {
                if c.logit() > max {
                    max = c.logit();
                }
            }
            for c in &collected {
                sum += ((c.logit() - max) as f64).exp();
                if c.id() == want {
                    truth = c.logit();
                }
            }
            if truth.is_finite() && sum > 0.0 {
                total += truth - max - (sum.ln() as f32);
                counted += 1;
            }
        }
        if counted == 0 {
            return 0.0;
        }
        (total / counted as f32).exp()
    }

    fn accepts(&self, sentence: &str) -> bool {
        // Same scale as the other decoder backends; re-derive with
        // examples/calibrate.rs before trusting it for a new model.
        self.score_sentence(sentence) > 0.003
    }
}
