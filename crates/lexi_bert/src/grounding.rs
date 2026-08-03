//! Checking a model's factual claims against the engine's taxonomy.
//!
//! # Why this and not sampling
//!
//! Temperature is the obvious lever and it is the wrong one. Measured over
//! this crate's question set (examples/temperature.rs):
//!
//! ```text
//! temp   consistency   contradictions
//! 0.0          1.000                3
//! 0.3          0.369                4
//! 0.7          0.200                3
//! ```
//!
//! Greedy decoding repeats itself perfectly and is wrong just as often. Lower
//! temperature makes a model CONSISTENT, not correct — it commits to its
//! single most likely continuation, and if that continuation is a confident
//! fabrication it produces the same fabrication every time.
//!
//! What does help is checking. The engine holds a hand-built taxonomy that
//! knows a bear is not a canine, so a claim the model makes can be TESTED
//! rather than trusted. That is the asymmetry this whole crate exists to
//! exploit: the model supplies fluency it cannot verify, the engine supplies
//! verification it cannot generate.
//!
//! # What is and is not judged
//!
//! Only explicit enumerations — "the canine family includes wolves, foxes and
//! bears" — because those are the claims whose truth conditions are clear. A
//! word outside the taxonomy is UNJUDGEABLE and is never counted: an
//! unrecognised word is the engine's ignorance, not the model's lie. An
//! earlier version of this counted every known non-member and reported 15
//! contradictions for a sentence that was entirely correct.

use lexicon_grammaticae::WordNet;

/// One claim the taxonomy contradicts.
#[derive(Debug, Clone, PartialEq)]
pub struct Contradiction {
    /// The thing the model claimed membership for.
    pub claimed: String,
    /// The category it was claimed to belong to.
    pub category: String,
    /// What the taxonomy says it actually is, when it can say — the
    /// derivation, so the objection can be stated rather than asserted.
    pub actually: Option<String>,
}

impl std::fmt::Display for Contradiction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.actually {
            Some(a) => write!(f, "a {} is not a {} — it is a {}", self.claimed, self.category, a),
            None => write!(f, "a {} is not a {}", self.claimed, self.category),
        }
    }
}

/// Phrases that introduce a list of claimed members.
const ENUMERATORS: [&str; 4] = ["includes", "including", "such as", "like"];

/// Words that are structure, not members.
const NOT_MEMBERS: [&str; 12] = [
    "and", "the", "many", "more", "various", "other", "others", "them",
    "several", "some", "both", "etc",
];

/// Check `reply` for membership claims about `category` the taxonomy refutes.
pub fn contradictions(wn: &WordNet, reply: &str, category: &str) -> Vec<Contradiction> {
    let lower = reply.to_lowercase();
    let Some(start) = ENUMERATORS
        .iter()
        .filter_map(|e| lower.find(e).map(|i| i + e.len()))
        .min()
    else {
        return Vec::new();
    };
    let span = &lower[start..];
    let span = span.split(['.', ';', ':']).next().unwrap_or(span);

    let mut out: Vec<Contradiction> = Vec::new();
    for raw in span.split([',', ' ']) {
        let w = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if w.len() < 3 || NOT_MEMBERS.contains(&w) {
            continue;
        }
        for cand in [w.to_string(), w.trim_end_matches('s').to_string()] {
            if wn.depth(&cand).is_none() {
                continue; // outside the taxonomy — no opinion, ever
            }
            if wn.is_a(&cand, category) {
                break; // the claim holds
            }
            if !out.iter().any(|c| c.claimed == cand) {
                // Name what it actually is, so the objection carries a reason.
                let actually = wn.get_hypernyms(&cand).into_iter().next();
                out.push(Contradiction {
                    claimed: cand,
                    category: category.to_string(),
                    actually,
                });
            }
            break;
        }
    }
    out
}

/// The category a question is about, when the taxonomy knows it.
///
/// Cheap and deliberately so: it looks for a word the taxonomy recognises and
/// takes its immediate parent as the category under discussion. That is enough
/// to check "what is a dog?" without a parser, and it returns None rather than
/// guessing when nothing matches.
pub fn topic_category(wn: &WordNet, question: &str) -> Option<String> {
    for raw in question.to_lowercase().split_whitespace() {
        let w = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if w.len() < 3 {
            continue;
        }
        if wn.depth(w).is_some() {
            if let Some(parent) = wn.get_hypernyms(w).into_iter().next() {
                return Some(parent);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wn() -> WordNet {
        WordNet::new()
    }

    #[test]
    fn a_false_membership_claim_is_caught_with_its_reason() {
        let found = contradictions(
            &wn(),
            "The canine family includes wolves, foxes and bears.",
            "canine",
        );
        assert_eq!(found.len(), 1, "only the bear is wrong: {found:?}");
        assert_eq!(found[0].claimed, "bear");
        // The objection must carry a derivation, not just a refusal.
        assert!(found[0].actually.is_some(), "should say what a bear actually is");
        assert!(found[0].to_string().contains("not a canine"));
    }

    #[test]
    fn a_correct_claim_is_left_alone() {
        let found =
            contradictions(&wn(), "The canine family includes wolves, foxes and coyotes.", "canine");
        assert!(found.is_empty(), "this claim is true: {found:?}");
    }

    #[test]
    fn words_outside_the_taxonomy_are_never_counted() {
        // Unrecognised words are the ENGINE's ignorance, not the model's lie.
        let found = contradictions(
            &wn(),
            "The canine family includes German shepherds and Dalmatians.",
            "canine",
        );
        assert!(found.is_empty(), "unknown breeds must not be flagged: {found:?}");
    }

    #[test]
    fn a_sentence_making_no_membership_claim_is_not_judged() {
        // The bug that made the first metric useless: counting every known
        // non-member word, whether or not membership was ever claimed.
        let found = contradictions(&wn(), "A dog is a domesticated animal.", "canine");
        assert!(found.is_empty(), "no enumeration means no claim: {found:?}");
    }

    #[test]
    fn the_topic_category_comes_from_the_taxonomy_or_not_at_all() {
        assert!(topic_category(&wn(), "What is a dog?").is_some());
        assert_eq!(topic_category(&wn(), "zzz qqq wwq?"), None);
    }
}
