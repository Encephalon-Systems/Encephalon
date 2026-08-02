//! The model interface, and a stub that needs no weights.
//!
//! Everything in the harness talks to [`LanguageModel`] rather than to a
//! specific backend, for three reasons: the real weights are a gitignored
//! download so tests cannot depend on them; the interesting comparisons are
//! between BACKENDS as much as against the engine; and a trait keeps the Burn
//! dependency behind a feature flag rather than in every build.

/// What the harness needs from a language model.
///
/// Deliberately small. A masked-fill ranking and a whole-sentence
/// acceptability score are enough for both directions of the experiment, and
/// every extra method is one more thing a new backend must implement before it
/// can be compared.
pub trait LanguageModel {
    /// Human-readable name, used in reports so a result is attributable.
    fn name(&self) -> &str;

    /// Rank `candidates` as fillers for the hole between `prefix` and `suffix`,
    /// best first, with a score in `0.0..=1.0`.
    fn rank_fillers(&self, prefix: &str, suffix: &str, candidates: &[String])
        -> Vec<(String, f32)>;

    /// How acceptable the model finds a whole sentence, in `0.0..=1.0`.
    fn score_sentence(&self, sentence: &str) -> f32;

    /// The model's yes/no call, for comparison with the engine's. Default
    /// thresholds at 0.5; a backend with a calibrated threshold should override.
    fn accepts(&self, sentence: &str) -> bool {
        self.score_sentence(sentence) > 0.5
    }
}

/// A deterministic stand-in with no weights and no dependencies.
///
/// It is NOT a language model and must not be reported as one. It exists so
/// the harness has something to exercise in tests, and so a clone with no
/// weights still builds and passes. Its "score" is a crude surface heuristic —
/// length and a few function words — which makes it a useful FLOOR: any real
/// model that cannot beat the stub against the engine's labelled pairs has
/// told you something.
#[derive(Debug, Default, Clone)]
pub struct StubModel;

impl StubModel {
    pub fn new() -> Self {
        Self
    }
}

impl LanguageModel for StubModel {
    fn name(&self) -> &str {
        "stub (surface heuristic, not a language model)"
    }

    fn rank_fillers(
        &self,
        _prefix: &str,
        _suffix: &str,
        candidates: &[String],
    ) -> Vec<(String, f32)> {
        // Deterministic and content-free: shorter first, ties alphabetical.
        // Anything cleverer would invite mistaking the stub for a model.
        let mut out: Vec<(String, f32)> = candidates
            .iter()
            .map(|c| {
                let score = 1.0 / (1.0 + c.chars().count() as f32);
                (c.clone(), score)
            })
            .collect();
        out.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        out
    }

    fn score_sentence(&self, sentence: &str) -> f32 {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        if words.is_empty() {
            return 0.0;
        }
        // A sentence-shaped string tends to have a determiner or pronoun and a
        // handful of words. That is all this claims to know.
        let has_function_word = words.iter().any(|w| {
            matches!(
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
                    .as_str(),
                "the" | "a" | "an" | "he" | "she" | "it" | "they" | "we" | "i" | "is" | "was"
            )
        });
        let length_ok = (2..=25).contains(&words.len());
        match (has_function_word, length_ok) {
            (true, true) => 0.75,
            (true, false) | (false, true) => 0.5,
            (false, false) => 0.25,
        }
    }
}

/// Load the best available model: the real backend when its weights are on
/// disk, the stub otherwise.
///
/// Returns the model AND a note saying which was chosen, because a benchmark
/// that does not say what it ran is not a benchmark. Weights are a gitignored
/// download, so "the stub" is the normal answer on a fresh clone and the
/// caller must be able to see that in the output rather than infer it.
pub fn load_default(lexicon: &lexicon_grammaticae::Lexicon) -> (Box<dyn LanguageModel + '_>, String) {
    // Prefer the PRETRAINED model. The engine's own classifier learned from the
    // Validator, so it agrees with the engine partly by construction; TinyLlama
    // knows nothing about this project and is therefore the more informative
    // comparison — and unlike an encoder it can also SPEAK. Weights are a
    // gitignored download, so this branch does not fire on a fresh clone.
    let weights = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights/tinyllama");
    match crate::tinyllama::TinyLlama::load(&weights) {
        Ok(m) => {
            let note = format!("using {}", m.name());
            return (Box::new(m), note);
        }
        Err(e) => eprintln!("  (no TinyLlama: {e})"),
    }
    match crate::grammar_net::GrammarNet::load(lexicon) {
        Ok(m) => {
            let note = format!("using {}", m.name());
            (Box::new(m), note)
        }
        Err(e) => (
            Box::new(StubModel::new()),
            format!("{e} — falling back to the stub, which is NOT a language model"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stub_is_deterministic() {
        let m = StubModel::new();
        let cands: Vec<String> = ["barked", "slept", "a"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            m.rank_fillers("the dog", ".", &cands),
            m.rank_fillers("the dog", ".", &cands),
            "the same question must give the same answer"
        );
    }

    #[test]
    fn the_stub_scores_are_bounded() {
        let m = StubModel::new();
        for s in ["", "the dog barked", "x", "the dog barked and the cat slept"] {
            let v = m.score_sentence(s);
            assert!((0.0..=1.0).contains(&v), "{s:?} scored {v}");
        }
    }
}
