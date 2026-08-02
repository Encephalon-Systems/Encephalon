//! DistilBERT as a masked language model.
//!
//! This is the real thing the crate was built to point at the engine: a
//! pretrained transformer with an actual token distribution, rather than the
//! engine's own small nets (which learned FROM the engine and so agree with it
//! partly by construction).
//!
//! Two capabilities, and the difference matters:
//!
//!   * [`rank_fillers`] is what DistilBERT is FOR. Put `[MASK]` in the slot,
//!     run one forward pass, read the probability of each candidate directly
//!     off the distribution. Exact and cheap.
//!   * `score_sentence` has no such natural definition for a masked LM, so it
//!     is a pseudo-log-likelihood: mask each token in turn and average the log
//!     probability of what was really there. That is N forward passes for an
//!     N-token sentence — accurate, and deliberately not pretending to be free.
//!
//! Weights are a gitignored download (`weights/`), so [`DistilBert::load`]
//! reports a clear error when they are absent and the caller falls back.

use std::path::Path;

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::distilbert::{Config, DistilBertForMaskedLM};
use tokenizers::Tokenizer;

use crate::model::LanguageModel;

pub struct DistilBert {
    model: DistilBertForMaskedLM,
    tokenizer: Tokenizer,
    device: Device,
    mask_id: u32,
    name: String,
}

impl DistilBert {
    /// Load from a directory holding `config.json`, `tokenizer.json` and
    /// `model.safetensors`.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let cfg_path = dir.join("config.json");
        let tok_path = dir.join("tokenizer.json");
        let wts_path = dir.join("model.safetensors");
        for (what, p) in [("config", &cfg_path), ("tokenizer", &tok_path), ("weights", &wts_path)] {
            if !p.exists() {
                return Err(format!("no {what} at {}", p.display()));
            }
        }

        let cfg_text = std::fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
        let config: Config = serde_json::from_str(&cfg_text).map_err(|e| e.to_string())?;
        let tokenizer = Tokenizer::from_file(&tok_path).map_err(|e| e.to_string())?;
        let mask_id = tokenizer
            .token_to_id("[MASK]")
            .ok_or_else(|| "tokenizer has no [MASK] token".to_string())?;

        let device = Device::Cpu;
        // SAFETY: mmap of a file we just checked exists; candle's own examples
        // load weights this way.
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[wts_path], DType::F32, &device)
                .map_err(|e| e.to_string())?
        };
        let model = DistilBertForMaskedLM::load(vb, &config).map_err(|e| e.to_string())?;

        Ok(Self {
            model,
            tokenizer,
            device,
            mask_id,
            name: "DistilBERT (distilbert-base-uncased, masked LM)".to_string(),
        })
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>, String> {
        Ok(self
            .tokenizer
            .encode(text, true)
            .map_err(|e| e.to_string())?
            .get_ids()
            .to_vec())
    }

    /// Log-softmax row for position `pos`, given `ids`.
    fn logprobs_at(&self, ids: &[u32], pos: usize) -> Result<Vec<f32>, String> {
        let n = ids.len();
        let input = Tensor::new(ids, &self.device)
            .and_then(|t| t.reshape((1, n)))
            .map_err(|e| e.to_string())?;
        // ZEROS, not ones. candle's DistilBERT does
        // `masked_fill(scores, mask, -inf)`, so the mask marks positions to
        // SUPPRESS — an all-ones mask hides every token, every score becomes
        // -inf and the softmax comes back NaN. Attending to everything means
        // masking nothing.
        let mask = Tensor::zeros((1, n), DType::U8, &self.device).map_err(|e| e.to_string())?;
        let out = self.model.forward(&input, &mask).map_err(|e| e.to_string())?;
        let row = out
            .i((0, pos))
            .and_then(|r| candle_nn::ops::log_softmax(&r, candle_core::D::Minus1))
            .and_then(|r| r.to_vec1::<f32>())
            .map_err(|e| e.to_string())?;
        Ok(row)
    }
}

use candle_core::IndexOp;

impl LanguageModel for DistilBert {
    fn name(&self) -> &str {
        &self.name
    }

    fn rank_fillers(
        &self,
        prefix: &str,
        suffix: &str,
        candidates: &[String],
    ) -> Vec<(String, f32)> {
        // One forward pass over the masked sentence, then read each candidate's
        // probability straight off the distribution. This is the query a
        // masked LM answers natively.
        let masked = crate::masked::fill_public(prefix, "[MASK]", suffix);
        let Ok(ids) = self.encode(&masked) else { return Vec::new() };
        let Some(pos) = ids.iter().position(|id| *id == self.mask_id) else {
            return Vec::new();
        };
        let Ok(logprobs) = self.logprobs_at(&ids, pos) else { return Vec::new() };

        let mut scored: Vec<(String, f32)> = candidates
            .iter()
            .map(|c| {
                // A candidate may tokenize to several word-pieces; score by its
                // FIRST piece, which is what occupies the masked position.
                let score = self
                    .tokenizer
                    .encode(c.as_str(), false)
                    .ok()
                    .and_then(|e| e.get_ids().first().copied())
                    .and_then(|id| logprobs.get(id as usize).copied())
                    .map(|lp| lp.exp())
                    .unwrap_or(0.0);
                (c.clone(), score)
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
        // Pseudo-log-likelihood: mask each token in turn, average the log
        // probability of the token that was actually there, then map to 0..1.
        // A masked LM has no single-pass sentence probability, and pretending
        // otherwise would make the number meaningless.
        let Ok(ids) = self.encode(sentence) else { return 0.0 };
        if ids.len() <= 2 {
            return 0.0; // just [CLS]/[SEP]
        }
        let mut total = 0.0f32;
        let mut counted = 0usize;
        for pos in 1..ids.len() - 1 {
            let mut probe = ids.clone();
            let truth = probe[pos];
            probe[pos] = self.mask_id;
            let Ok(lp) = self.logprobs_at(&probe, pos) else { continue };
            if let Some(v) = lp.get(truth as usize) {
                total += *v;
                counted += 1;
            }
        }
        if counted == 0 {
            return 0.0;
        }
        let mean_logprob = total / counted as f32;
        // exp() of a mean log-prob is a per-token likelihood in 0..1. Typical
        // fluent English lands well below 1, so this is a RANKING signal; the
        // 0.5 accept threshold from the trait would reject almost everything,
        // which is why `accepts` is overridden below.
        mean_logprob.exp()
    }

    fn accepts(&self, sentence: &str) -> bool {
        // Calibrated against per-token likelihood rather than the trait's 0.5.
        // Fluent English sits around 0.05-0.30 per token here; genuine word
        // salad falls far below. The threshold is a measurement, not a
        // principle — see examples/experiment.rs, which prints the raw scores
        // so it can be re-derived.
        self.score_sentence(sentence) > 0.02
    }
}
