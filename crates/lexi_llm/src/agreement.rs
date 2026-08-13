//! Model → engine: does the model agree about grammaticality?
//!
//! The engine ships hand-checked labelled data for exactly this question — the
//! `MUST_REJECT` / `MUST_ACCEPT` lists in its negative ratchet are minimal
//! pairs a person verified. Scoring a model against them gives a confusion
//! matrix against a rule-based ground truth.
//!
//! The aggregate is the least interesting output. [`Agreement::disagreements`]
//! keeps every case where the two differ, because one of them is wrong there
//! and a concrete sentence is what lets you find out which.

use serde::{Deserialize, Serialize};

/// One case where the model and the engine differ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Disagreement {
    pub sentence: String,
    /// What the engine said.
    pub engine_valid: bool,
    /// What the model said.
    pub model_valid: bool,
    /// The model's raw score, so a near-miss is distinguishable from a
    /// confident error.
    pub model_score: f32,
    /// The engine's reasons, when it rejected.
    pub engine_issues: Vec<String>,
}

/// A confusion matrix, taking the ENGINE as ground truth.
///
/// That framing is a choice and worth stating: the engine is rule-based and
/// hand-checked, so it is the better reference of the two — but it is not
/// infallible, and a disagreement is evidence about both. Several bugs fixed
/// in this repo were found exactly this way.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Agreement {
    /// Both accept.
    pub both_accept: usize,
    /// Both reject.
    pub both_reject: usize,
    /// Model accepts what the engine rejects.
    pub model_over_accepts: usize,
    /// Model rejects what the engine accepts.
    pub model_over_rejects: usize,
    pub disagreements: Vec<Disagreement>,
}

impl Agreement {
    pub fn total(&self) -> usize {
        self.both_accept + self.both_reject + self.model_over_accepts + self.model_over_rejects
    }

    /// Fraction of cases where the two agree. `None` for an empty run rather
    /// than a fabricated 1.0 or 0.0.
    pub fn accuracy(&self) -> Option<f64> {
        let n = self.total();
        (n > 0).then(|| (self.both_accept + self.both_reject) as f64 / n as f64)
    }

    /// Agreement on the sentences the engine ACCEPTS — the model's recall
    /// against the engine.
    pub fn recall(&self) -> Option<f64> {
        let n = self.both_accept + self.model_over_rejects;
        (n > 0).then(|| self.both_accept as f64 / n as f64)
    }

    /// Agreement on the sentences the engine REJECTS. This is the number that
    /// matters most for a language model, which will happily accept fluent
    /// nonsense.
    pub fn specificity(&self) -> Option<f64> {
        let n = self.both_reject + self.model_over_accepts;
        (n > 0).then(|| self.both_reject as f64 / n as f64)
    }

    fn record(&mut self, sentence: &str, engine_valid: bool, model_valid: bool, score: f32, issues: Vec<String>) {
        match (engine_valid, model_valid) {
            (true, true) => self.both_accept += 1,
            (false, false) => self.both_reject += 1,
            (false, true) => self.model_over_accepts += 1,
            (true, false) => self.model_over_rejects += 1,
        }
        if engine_valid != model_valid {
            self.disagreements.push(Disagreement {
                sentence: sentence.to_string(),
                engine_valid,
                model_valid,
                model_score: score,
                engine_issues: issues,
            });
        }
    }
}

/// Score a model against the engine over `sentences`.
pub fn compare(
    model: &dyn crate::LanguageModel,
    validator: &lexicon_grammaticae::Validator,
    sentences: &[String],
) -> Agreement {
    let mut agreement = Agreement::default();
    for s in sentences {
        let verdict = crate::judge(validator, s);
        let score = model.score_sentence(s);
        agreement.record(s, verdict.valid, model.accepts(s), score, verdict.issues);
    }
    agreement
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_are_none_on_an_empty_run() {
        let a = Agreement::default();
        assert_eq!(a.accuracy(), None, "an empty run has no accuracy, not 0% or 100%");
        assert_eq!(a.recall(), None);
        assert_eq!(a.specificity(), None);
    }

    #[test]
    fn the_matrix_adds_up_and_keeps_every_disagreement() {
        let mut a = Agreement::default();
        a.record("ok", true, true, 0.9, vec![]);
        a.record("bad", false, false, 0.1, vec!["nope".into()]);
        a.record("fluent nonsense", false, true, 0.8, vec!["nope".into()]);
        a.record("odd but fine", true, false, 0.2, vec![]);
        assert_eq!(a.total(), 4);
        assert_eq!(a.accuracy(), Some(0.5));
        assert_eq!(a.recall(), Some(0.5));
        assert_eq!(a.specificity(), Some(0.5));
        assert_eq!(a.disagreements.len(), 2, "both mismatches must be kept, not just counted");
        assert!(a.disagreements.iter().any(|d| d.sentence == "fluent nonsense"));
    }
}
