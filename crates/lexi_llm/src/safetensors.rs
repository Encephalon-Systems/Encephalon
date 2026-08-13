//! Full-precision safetensors, via candle's Qwen2 implementation.
//!
//! This is what runs DeepSeek-R1-Distill-Qwen-1.5B: its config declares
//! `Qwen2ForCausalLM`, which candle-transformers implements, so the weights
//! load without conversion to GGUF.
//!
//! # What this costs, said plainly
//!
//! safetensors is CPU-only here. candle's GPU backends are CUDA and Metal —
//! there is no Vulkan path — so on an AMD card this runs on the processor
//! however capable the GPU is. A quantized GGUF through llama.cpp is the route
//! to Vulkan, and it is a different route, not a flag on this one. Loading is
//! also slower and hungrier: 3.5GB of bf16 rather than ~1GB quantized.
//!
//! What it buys is that a downloaded safetensors model works TODAY, without
//! re-downloading anything.

use std::cell::RefCell;
use std::path::Path;

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::generation::LogitsProcessor;
use candle_transformers::models::qwen2::{Config, ModelForCausalLM};
use tokenizers::Tokenizer;

use crate::chat::{self, Template};
use crate::model::LanguageModel;

/// R1 distills reason before answering, so a reply needs room for the
/// `<think>` block that `chat::clean` then discards.
const MAX_NEW_TOKENS: usize = 320;

pub struct SafetensorsModel {
    model: RefCell<ModelForCausalLM>,
    tokenizer: Tokenizer,
    device: Device,
    template: Template,
    eos: u32,
    name: String,
}

impl SafetensorsModel {
    /// Load from a directory holding `config.json`, `tokenizer.json` and one or
    /// more `*.safetensors`.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let cfg_path = dir.join("config.json");
        let tok_path = dir.join("tokenizer.json");
        if !cfg_path.exists() {
            return Err(format!(
                "no config.json at {} — safetensors carry weights but not the \
                 architecture, so the config is required",
                cfg_path.display()
            ));
        }
        if !tok_path.exists() {
            return Err(format!("no tokenizer at {}", tok_path.display()));
        }

        let cfg_text = std::fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
        let config: Config = serde_json::from_str(&cfg_text)
            .map_err(|e| format!("{} is not a Qwen2 config: {e}", cfg_path.display()))?;

        // A model may be sharded across several files.
        let mut shards: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|f| f.path())
            .filter(|p| {
                p.extension().map(|e| e == "safetensors").unwrap_or(false)
                    && !p.to_string_lossy().ends_with(".part")
            })
            .collect();
        if shards.is_empty() {
            return Err(format!("no .safetensors in {}", dir.display()));
        }
        shards.sort();

        let tokenizer = Tokenizer::from_file(&tok_path).map_err(|e| e.to_string())?;
        let template = Template::detect(&tokenizer);
        let eos = tokenizer
            .token_to_id("<｜end▁of▁sentence｜>")
            .or_else(|| tokenizer.token_to_id("<|endoftext|>"))
            .or_else(|| tokenizer.token_to_id("</s>"))
            .unwrap_or(151643);

        let device = Device::Cpu;
        // F32 on CPU: candle's bf16 kernels are markedly slower there, and with
        // 55GB free the memory is the cheaper side of that trade.
        // SAFETY: mmap of files just verified to exist; candle's own examples
        // load weights this way.
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&shards, DType::F32, &device)
                .map_err(|e| e.to_string())?
        };
        let model = ModelForCausalLM::new(&config, vb)
            .map_err(|e| format!("cannot build a Qwen2 model from these weights: {e}"))?;

        Ok(Self {
            model: RefCell::new(model),
            tokenizer,
            device,
            template,
            eos,
            name: format!(
                "{} (safetensors, candle, CPU)",
                dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
            ),
        })
    }

    fn generate(&self, prompt: &str, seed: u64, temperature: f64) -> Result<String, String> {
        let encoding = self.tokenizer.encode(prompt, true).map_err(|e| e.to_string())?;
        let mut tokens: Vec<u32> = encoding.get_ids().to_vec();
        let mut model = self.model.borrow_mut();
        // The KV cache is per-conversation, not per-process: leaving it in
        // place would make every reply continue the previous one's state.
        model.clear_kv_cache();

        let mut sampler = if temperature <= f64::EPSILON {
            LogitsProcessor::new(seed, None, None)
        } else {
            LogitsProcessor::new(seed, Some(temperature), Some(0.9))
        };

        let mut produced: Vec<u32> = Vec::new();
        let mut offset = 0usize;
        for step in 0..MAX_NEW_TOKENS {
            let context: &[u32] =
                if step == 0 { &tokens } else { &tokens[tokens.len() - 1..] };
            let input = Tensor::new(context, &self.device)
                .and_then(|t| t.reshape((1, context.len())))
                .map_err(|e| e.to_string())?;
            let logits = model.forward(&input, offset).map_err(|e| e.to_string())?;
            let logits = logits
                .squeeze(0)
                .and_then(|l| l.to_dtype(DType::F32))
                .map_err(|e| e.to_string())?;
            // Qwen2 returns the last position only; be tolerant either way.
            let row = if logits.rank() == 2 {
                let n = logits.dim(0).map_err(|e| e.to_string())?;
                logits.get(n - 1).map_err(|e| e.to_string())?
            } else {
                logits
            };
            offset += context.len();

            let next = sampler.sample(&row).map_err(|e| e.to_string())?;
            if next == self.eos {
                break;
            }
            tokens.push(next);
            produced.push(next);
        }

        self.tokenizer.decode(&produced, true).map_err(|e| e.to_string())
    }

    /// Reply, given the recent transcript and the facts read out of memory.
    pub fn reply_with_facts(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
    ) -> Result<String, String> {
        self.reply_at(history, user, facts, seed, crate::gguf::DEFAULT_TEMPERATURE)
    }

    /// Reply at an explicit temperature, so sampling can be measured.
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

impl LanguageModel for SafetensorsModel {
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

    fn score_sentence(&self, sentence: &str) -> f32 {
        let Ok(encoding) = self.tokenizer.encode(sentence, true) else {
            return 0.0;
        };
        let ids = encoding.get_ids();
        if ids.len() < 2 {
            return 0.0;
        }
        let mut model = self.model.borrow_mut();
        model.clear_kv_cache();
        let mut total = 0.0f32;
        let mut counted = 0usize;
        for pos in 0..ids.len() - 1 {
            let Ok(input) =
                Tensor::new(&ids[pos..=pos], &self.device).and_then(|t| t.reshape((1, 1)))
            else {
                return 0.0;
            };
            let Ok(logits) = model.forward(&input, pos) else { return 0.0 };
            let Ok(row) = logits
                .squeeze(0)
                .and_then(|l| if l.rank() == 2 { l.get(0) } else { Ok(l) })
                .and_then(|l| l.to_dtype(DType::F32))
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
        // Not inherited from the GGUF backend: a different model has a
        // different likelihood scale, and reusing a threshold calibrated
        // elsewhere is how a number stops meaning anything. Re-derive with
        // examples/calibrate.rs against this model before trusting it.
        self.score_sentence(sentence) > 0.003
    }
}
