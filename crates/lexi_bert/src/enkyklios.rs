//! Answering zoology questions from Enkyklios's Prolog facts, the same shape
//! as [`crate::tools`] but pointed at a different knowledge source.
//!
//! # Why this and not `grounding`
//!
//! `grounding` checks claims against `lexicon_grammaticae`'s WordNet, which
//! knows IS-A: a wolf is a canine, a canine is a mammal. It has no opinion on
//! ATTRIBUTES — how much a wolf weighs, whether it's dangerous, whether it
//! eats meat. Enkyklios's Prolog knowledge base holds exactly those facts
//! for the zoology domain (see `crates/lexicon_enkyklios/knowledge/zoology`),
//! so this module answers a different class of question: not "what kind of
//! thing is X" but "what is true of X".
//!
//! # What is and isn't answered
//!
//! A narrow, explicit set of question frames — "how much does X weigh",
//! "is X dangerous [to humans]", "is X a carnivore", "is X flightless" — the
//! same deliberately-small-machinery choice `tools::is_social` makes for its
//! own gate. A miss here means the model answers unaided, which is the safe
//! failure: an unmatched question is silence, not a wrong answer.
//!
//! A "no" is never invented from absence. `dangerous_to_humans(X, true)`
//! failing to hold means the KB has no fact on the matter, not that X is
//! safe — the same closed-world caution `grounding`'s module docs describe
//! for WordNet membership. Only positive matches are ever surfaced.

use lexicon_enkyklios::{term_to_display, KnowledgeBase};

use crate::tools::{Consulted, Kind};

/// Builds the knowledge base once. Mirrors [`crate::engine`]: hold the
/// result for the life of the process rather than reloading per turn —
/// consulting every `.pl` file again on each question would dwarf the
/// model's own latency for nothing.
///
/// `None` when the knowledge directory can't be loaded (a checkout missing
/// `crates/lexicon_enkyklios/knowledge`, for instance). That's a missing
/// optional grounding source, not a reason to refuse to run the harness —
/// same philosophy as [`crate::model::load_default`] falling back to the
/// stub when weights aren't present.
pub fn engine() -> Option<KnowledgeBase> {
    match lexicon_enkyklios::init() {
        Ok(kb) => Some(kb),
        Err(e) => {
            eprintln!("lexicon_enkyklios unavailable, zoology grounding disabled: {e}");
            None
        }
    }
}

/// Ask the knowledge base whether `input` matches a question shape it can
/// answer about a species. `None` for everything else — most turns aren't
/// zoology questions, and a false-positive match would attach an irrelevant
/// "fact" to the prompt, which is worse than answering unaided.
pub fn consult(kb: &mut KnowledgeBase, input: &str) -> Option<Consulted> {
    let lower = input.trim().to_lowercase();
    let lower = lower.trim_end_matches(['?', '.']);

    for prefix in ["how much does ", "how heavy is "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let species = rest.trim_end_matches("weigh").trim();
            return weight(kb, species);
        }
    }
    for prefix in ["what is the weight of ", "weight of "] {
        if let Some(species) = lower.strip_prefix(prefix) {
            return weight(kb, species.trim());
        }
    }
    for prefix in ["is ", "are "] {
        let Some(rest) = lower.strip_prefix(prefix) else { continue };
        if let Some(species) = rest
            .strip_suffix("dangerous to humans")
            .or_else(|| rest.strip_suffix("dangerous"))
        {
            return dangerous(kb, species.trim());
        }
        if let Some(species) = rest
            .strip_suffix("a carnivore")
            .or_else(|| rest.strip_suffix("carnivorous"))
        {
            return carnivore(kb, species.trim());
        }
        if let Some(species) = rest.strip_suffix("flightless") {
            return flightless(kb, species.trim());
        }
    }
    None
}

/// Turns "a blue whale" / "the Blue Whale" into the atom the facts use:
/// `blue_whale`. Best-effort — a species the KB doesn't have just won't
/// match any fact, the same safe miss as an unparsed question.
fn to_atom(species: &str) -> String {
    species
        .trim()
        .trim_start_matches("a ")
        .trim_start_matches("an ")
        .trim_start_matches("the ")
        .trim()
        .to_lowercase()
        .replace(' ', "_")
}

fn weight(kb: &mut KnowledgeBase, species: &str) -> Option<Consulted> {
    let atom = to_atom(species);
    let bindings = kb.query_all(&format!("weight_kg({atom}, W).")).ok()?;
    let w = bindings.first()?.get("W")?;
    Some(Consulted {
        kind: Kind::LookedUp,
        answer: format!("a {} weighs about {} kg", atom.replace('_', " "), term_to_display(w)),
    })
}

fn dangerous(kb: &mut KnowledgeBase, species: &str) -> Option<Consulted> {
    let atom = to_atom(species);
    let is_dangerous = kb.query_succeeds(&format!("dangerous_to_humans({atom}, true).")).ok()?;
    is_dangerous.then(|| Consulted {
        kind: Kind::LookedUp,
        answer: format!("a {} is considered dangerous to humans", atom.replace('_', " ")),
    })
}

fn carnivore(kb: &mut KnowledgeBase, species: &str) -> Option<Consulted> {
    let atom = to_atom(species);
    let is_carnivore = kb.query_succeeds(&format!("carnivore({atom}).")).ok()?;
    is_carnivore.then(|| Consulted {
        kind: Kind::LookedUp,
        answer: format!("a {} is a carnivore", atom.replace('_', " ")),
    })
}

fn flightless(kb: &mut KnowledgeBase, species: &str) -> Option<Consulted> {
    let atom = to_atom(species);
    let is_flightless = kb.query_succeeds(&format!("flightless({atom}, true).")).ok()?;
    is_flightless.then(|| Consulted {
        kind: Kind::LookedUp,
        answer: format!("a {} is flightless", atom.replace('_', " ")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kb() -> KnowledgeBase {
        lexicon_enkyklios::init().expect("the zoology knowledge base should load in tests")
    }

    #[test]
    fn a_weight_question_is_answered_from_the_kb() {
        let c = consult(&mut kb(), "How much does a blue whale weigh?")
            .expect("blue whale has a weight_kg fact");
        assert_eq!(c.kind, Kind::LookedUp);
        assert!(c.answer.contains("blue whale"), "{c:?}");
        assert!(c.answer.chars().any(|ch| ch.is_ascii_digit()), "{c:?}");
    }

    #[test]
    fn a_dangerous_question_is_answered_when_the_kb_has_the_fact() {
        let c = consult(&mut kb(), "Is a lion dangerous to humans?")
            .expect("lion has dangerous_to_humans(_, true)");
        assert!(c.answer.contains("dangerous"), "{c:?}");
    }

    /// The closed-world guard: absence of a fact must never be read as "no".
    #[test]
    fn an_unknown_species_is_silence_not_a_false_negative() {
        assert_eq!(consult(&mut kb(), "Is a xyzzybeast dangerous?"), None);
        assert_eq!(consult(&mut kb(), "How much does a xyzzybeast weigh?"), None);
    }

    #[test]
    fn ordinary_conversation_does_not_match_any_frame() {
        assert_eq!(consult(&mut kb(), "I saw a lion at the zoo today."), None);
        assert_eq!(consult(&mut kb(), "hello"), None);
    }

    #[test]
    fn a_carnivore_question_is_answered() {
        let c = consult(&mut kb(), "Is a tiger a carnivore?").expect("tiger is a carnivore");
        assert!(c.answer.contains("carnivore"), "{c:?}");
    }
}