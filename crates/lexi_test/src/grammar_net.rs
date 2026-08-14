//! A REAL model backend: the engine's trained grammaticality classifier.
//!
//! The repo already contains a small Burn network trained on the Validator's
//! own verdicts, with its weights checked in as Postcard
//! (`src/ml/model/grammar.postcard`). Wrapping it as a [`LanguageModel`] means
//! the harness measures something on a fresh clone instead of only exercising
//! the stub.
//!
//! What this is and is not: it is a genuine neural classifier over POS-tag
//! features, and it is NOT a pretrained transformer. It learned from the engine,
//! so agreement with the engine is partly circular — the interesting number is
//! where it DISAGREES, because that is where a model trained on the rules has
//! generalised past them or failed to reach them.
//!
//! The module is pulled in via `#[path]`, exactly as the engine's own trainers
//! do, so the engine's source is untouched and Burn is linked only here.

#[path = "../../lexicon-grammaticae/src/ml/mod.rs"]
mod ml;

use lexicon_grammaticae::{resolve_like_validator, Lexicon};

use crate::model::LanguageModel;

/// The trained classifier, ready for inference.
pub struct GrammarNet<'a> {
    net: ml::model::GrammarNet<ml::train::InferBackend>,
    lexicon: &'a Lexicon,
    name: String,
}

impl<'a> GrammarNet<'a> {
    /// Load the checked-in weights.
    ///
    /// Returns a descriptive error rather than panicking when they are absent:
    /// the trainers can be re-run (`make ml`) and a tree mid-retrain should not
    /// crash the harness.
    pub fn load(lexicon: &'a Lexicon) -> Result<Self, String> {
        let path = Self::weights_path();
        let net = ml::train::load(&path, ml::features::FEATURE_DIM)
            .ok_or_else(|| format!("no usable weights at {path}.postcard"))?;
        Ok(Self {
            net,
            lexicon,
            name: "grammar-net (Burn MLP over POS features, trained on the Validator)".to_string(),
        })
    }

    /// Where the engine's weights live.
    ///
    /// Deliberately NOT `ml::MODEL_PATH`. That constant is anchored to
    /// `CARGO_MANIFEST_DIR`, which expands to whichever crate COMPILES the
    /// module — and a `#[path]` include compiles it here, so it would resolve
    /// to `crates/lexi_test/src/ml/model/…`, a path that does not exist. The
    /// anchoring is right for the engine's own trainers and wrong for a
    /// foreign consumer; this walks to the engine crate explicitly instead.
    fn weights_path() -> String {
        let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(|p| p.join("lexicon-grammaticae"))
            .unwrap_or_default();
        engine.join("src/ml/model/grammar").display().to_string()
    }

    /// Encode a sentence the way the trainer did. This MUST mirror
    /// `Validator::validate` — `resolve_like_validator` is the shared pipeline
    /// that guarantees it, and skipping it would feed the net tags the engine
    /// never produces.
    fn features(&self, sentence: &str) -> Vec<f32> {
        let (words, tags) = resolve_like_validator(self.lexicon, sentence);
        let refs: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
        ml::features::encode(&tags, &refs)
    }
}

impl LanguageModel for GrammarNet<'_> {
    fn name(&self) -> &str {
        &self.name
    }

    fn rank_fillers(
        &self,
        prefix: &str,
        suffix: &str,
        candidates: &[String],
    ) -> Vec<(String, f32)> {
        // This net scores whole sentences, so a filler is ranked by the score
        // of the sentence it produces. That is the honest reading of "which
        // filler does the model prefer" for a sentence-level classifier.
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
        let row = self.features(sentence);
        ml::train::predict_proba(&self.net, &[row], ml::features::FEATURE_DIM)
            .first()
            .copied()
            .unwrap_or(0.0)
    }
}
