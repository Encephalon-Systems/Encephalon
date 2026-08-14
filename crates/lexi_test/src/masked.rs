//! Engine → model: can the engine tell the model something?
//!
//! The sharp instrument is a masked slot. Take a sentence with a hole, offer
//! candidate fillers, and compare two rankings:
//!
//!   * the MODEL's, from its own distribution;
//!   * the ENGINE's VERDICT on each filled sentence — a hard yes/no, plus the
//!     sense checker's grade where it has one.
//!
//! Where the model's top choice is a sentence the engine rejects, one of them
//! is wrong, and you have a concrete example rather than an aggregate. That is
//! the whole value: a rule-based engine can label a model's output at scale
//! without a human, and the cases it labels wrong are exactly the engine's own
//! bugs.

use serde::{Deserialize, Serialize};

/// What the engine thinks of one filled-in candidate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FillerVerdict {
    pub filler: String,
    pub sentence: String,
    /// The model's score and rank (0 = the model's first choice).
    pub model_score: f32,
    pub model_rank: usize,
    /// The engine's hard verdict.
    pub engine_valid: bool,
    /// The sense checker's grade, when it has an opinion.
    pub plausibility: Option<f32>,
}

/// One masked-slot experiment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaskedTrial {
    pub prefix: String,
    pub suffix: String,
    pub verdicts: Vec<FillerVerdict>,
}

impl MaskedTrial {
    /// The model's first choice, if there were any candidates.
    pub fn model_top(&self) -> Option<&FillerVerdict> {
        self.verdicts.iter().min_by_key(|v| v.model_rank)
    }

    /// Does the model's top choice produce a sentence the engine accepts?
    /// `None` when there were no candidates — not `false`, which would read as
    /// a failure the model never had the chance to commit.
    pub fn top_is_grammatical(&self) -> Option<bool> {
        self.model_top().map(|v| v.engine_valid)
    }

    /// Candidates the engine accepts, best-ranked first. The set the model
    /// SHOULD have preferred.
    pub fn grammatical(&self) -> Vec<&FillerVerdict> {
        let mut v: Vec<&FillerVerdict> = self.verdicts.iter().filter(|v| v.engine_valid).collect();
        v.sort_by_key(|v| v.model_rank);
        v
    }

    /// How far down the model's ranking the first grammatical filler sits.
    /// 0 means the model got it right; `None` means the engine accepted none
    /// of the candidates, which says the trial itself was badly built.
    pub fn rank_of_first_grammatical(&self) -> Option<usize> {
        self.grammatical().first().map(|v| v.model_rank)
    }
}

/// Run one masked-slot trial.
pub fn trial(
    model: &dyn crate::LanguageModel,
    validator: &lexicon_grammaticae::Validator,
    prefix: &str,
    suffix: &str,
    candidates: &[String],
) -> MaskedTrial {
    let ranked = model.rank_fillers(prefix, suffix, candidates);
    let verdicts = ranked
        .into_iter()
        .enumerate()
        .map(|(rank, (filler, score))| {
            let sentence = fill(prefix, &filler, suffix);
            let v = crate::judge(validator, &sentence);
            FillerVerdict {
                filler,
                sentence,
                model_score: score,
                model_rank: rank,
                engine_valid: v.valid,
                plausibility: v.plausibility,
            }
        })
        .collect();
    MaskedTrial { prefix: prefix.to_string(), suffix: suffix.to_string(), verdicts }
}

/// Public wrapper, for backends that need the same joining a trial will use —
/// a model must score the EXACT string the engine will later judge.
pub fn fill_public(prefix: &str, filler: &str, suffix: &str) -> String {
    fill(prefix, filler, suffix)
}

/// Join prefix + filler + suffix with sane spacing, so a suffix that starts
/// with punctuation does not gain a space before it.
fn fill(prefix: &str, filler: &str, suffix: &str) -> String {
    let mut out = String::from(prefix.trim_end());
    if !out.is_empty() {
        out.push(' ');
    }
    out.push_str(filler.trim());
    let suffix = suffix.trim_start();
    if !suffix.is_empty() {
        if !suffix.starts_with([',', '.', '!', '?', ';', ':']) {
            out.push(' ');
        }
        out.push_str(suffix);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filling_does_not_space_before_punctuation() {
        assert_eq!(fill("the dog", "barked", "."), "the dog barked.");
        assert_eq!(fill("the dog", "barked", "at the cat."), "the dog barked at the cat.");
        assert_eq!(fill("", "Run", "!"), "Run!");
    }

    #[test]
    fn an_empty_trial_reports_none_rather_than_failure() {
        let t = MaskedTrial { prefix: "x".into(), suffix: ".".into(), verdicts: vec![] };
        assert_eq!(t.top_is_grammatical(), None, "no candidates is not a failed trial");
        assert_eq!(t.rank_of_first_grammatical(), None);
    }
}
