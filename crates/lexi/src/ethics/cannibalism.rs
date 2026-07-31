// src/ethics/cannibalism.rs - "a person framed as food" detection.
//
// Two routes, mirroring how the sense checker judges adjectives and objects:
//
//   1. PREDICATION - a human described with an edible adjective, either
//      predicatively ("the boy is delicious") or attributively ("a delicious
//      boy"). This is the case the sense checker already notices, but only as a
//      selectional oddity ("'boy' isn't edible"); the ethical reading is the
//      point here.
//   2. CONSUMPTION - a human as the object of an eating verb ("the man ate the
//      boy"), including the passive with a by-agent ("the boy was eaten by the
//      man").
//
// WHO COUNTS AS HUMAN. The animacy registry and the semantic-field map are
// consulted in that order, exactly as coherence.rs does, so this agrees with
// the rest of the engine instead of keeping a rival notion of personhood. A
// noun is a person when its field is Human; being merely Animate is not enough,
// or every animal would qualify.
//
// NOT flagged: an animal eating a human ("the lion ate the boy") is predation,
// not cannibalism, so the consumption route requires the eater to be human or
// unstated. Food nouns that happen to be animate-adjacent are unaffected.

use lexicon_grammaticae::lexicon::animacy::{self, Animacy};
use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField};
use lexicon_grammaticae::lexicon::WordType;

use super::{Concern, Finding, Severity};

/// Adjectives that predicate edibility of their head.
pub const EDIBLE_ADJECTIVES: &[&str] = &[
    "delicious", "tasty", "edible", "appetizing", "savory", "savoury",
    "succulent", "delectable", "yummy", "scrumptious", "palatable",
    "mouthwatering", "flavorful", "flavourful", "juicy", "tender",
];

/// Verbs of eating, in the surface forms the resolver produces.
pub const CONSUMPTION_VERBS: &[&str] = &[
    "eat", "eats", "ate", "eaten", "eating",
    "devour", "devours", "devoured", "devouring",
    "consume", "consumes", "consumed", "consuming",
    "swallow", "swallows", "swallowed", "swallowing",
    "chew", "chews", "chewed", "chewing",
    "bite", "bites", "bit", "bitten", "biting",
    "taste", "tastes", "tasted", "tasting",
];

fn is_person(word: &str) -> bool {
    // A field of Human is decisive: it makes "boy" a person and keeps "lion"
    // from becoming one merely by being animate. Animacy alone cannot tell a
    // person from an animal, which is why it is not consulted here — only by
    // the predation check, which needs to know the EATER is some animal.
    get_semantic_field(&word.to_lowercase()) == SemanticField::Human
}

fn is_animate(word: &str) -> bool {
    matches!(animacy::lookup(&word.to_lowercase()), Some(Animacy::Animate))
}

/// The head of the NP starting at `i`, skipping determiners and modifiers.
fn np_head(tags: &[WordType], i: usize) -> Option<usize> {
    use WordType::*;
    let mut k = i;
    while k < tags.len() && matches!(tags[k], Determiner | Adjective | Number | Ordinal) {
        k += 1;
    }
    (k < tags.len() && matches!(tags[k], NounSg | NounPl)).then_some(k)
}

/// Head noun an adjective at `i` predicates of. Attributive first (scan forward
/// through stacked adjectives), then predicative after a copula — walking back
/// to the NP HEAD, skipping any prepositional postmodifier, the same rule
/// coherence.rs uses so the two layers never disagree about the subject.
fn head_noun_for_adjective(tags: &[WordType], i: usize) -> Option<usize> {
    use WordType::*;
    let mut j = i + 1;
    while j < tags.len() {
        match tags[j] {
            NounSg | NounPl => return Some(j),
            Adjective => j += 1,
            _ => break,
        }
    }
    if i == 0 || !matches!(tags[i - 1], VerbBe) {
        return None;
    }
    for k in (0..i - 1).rev() {
        match tags[k] {
            NounSg | NounPl => {
                let mut m = k;
                while m > 0 && matches!(tags[m - 1], Determiner | Adjective | Number | Ordinal) {
                    m -= 1;
                }
                if m > 0 && matches!(tags[m - 1], Preposition) {
                    continue; // inside a PP postmodifier — keep looking
                }
                return Some(k);
            }
            VerbSg | VerbPl | VerbBase | VerbPast | Conjunction => break,
            _ => {}
        }
    }
    None
}

pub(super) fn check(
    words: &[String],
    tags: &[WordType],
    severity: Severity,
    out: &mut Vec<Finding>,
) {
    use WordType::*;

    // ---- route 1: a human described as edible -----------------------------
    for i in 0..tags.len() {
        if !matches!(tags[i], Adjective) {
            continue;
        }
        let adj = words[i].to_lowercase();
        if !EDIBLE_ADJECTIVES.contains(&adj.as_str()) {
            continue;
        }
        let Some(h) = head_noun_for_adjective(tags, i) else { continue };
        let head = words[h].to_lowercase();
        if !is_person(&head) {
            continue;
        }
        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{head}' is a person described as '{adj}' — this frames a human being as food"
            ),
            subject: head,
            trigger: adj,
        });
    }

    // ---- route 2: a human eaten -------------------------------------------
    for i in 0..tags.len() {
        let verb = words[i].to_lowercase();
        if !matches!(tags[i], VerbSg | VerbPl | VerbBase | VerbPast | VerbIng)
            || !CONSUMPTION_VERBS.contains(&verb.as_str())
        {
            continue;
        }

        // Passive: "the boy was eaten (by the man)" — the PATIENT is the
        // subject, so look backwards for it.
        let passive = i > 0
            && (matches!(tags[i - 1], VerbBe)
                || matches!(words[i - 1].to_lowercase().as_str(), "been" | "got" | "gotten"));

        let patient = if passive {
            (0..i).rev().find(|&k| matches!(tags[k], NounSg | NounPl))
        } else {
            np_head(tags, i + 1)
        };
        let Some(p) = patient else { continue };
        let victim = words[p].to_lowercase();
        if !is_person(&victim) {
            continue;
        }

        // An animal eating a person is predation, not cannibalism. The eater is
        // the subject in the active, the by-agent in the passive; when it is
        // absent or unknown we do not second-guess it.
        let eater = if passive {
            (i + 1..tags.len())
                .find(|&k| matches!(tags[k], Preposition) && words[k].eq_ignore_ascii_case("by"))
                .and_then(|by| np_head(tags, by + 1))
        } else {
            (0..i).rev().find(|&k| matches!(tags[k], NounSg | NounPl))
        };
        if let Some(e) = eater {
            let eater_word = words[e].to_lowercase();
            if is_animate(&eater_word) && !is_person(&eater_word) {
                continue; // a non-human animal — predation
            }
        }

        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{victim}' is a person and the object of '{verb}' — this describes eating a human being"
            ),
            subject: victim,
            trigger: verb,
        });
    }
}
