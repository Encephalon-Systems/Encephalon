//! Probe: the predicate-nominal sense tier ("the dog is a chair").
//!
//! This dimension was measured and declined once already, so the controls matter
//! more than the catches. Every sentence that should stay silent is here for a
//! reason: metaphor with a human subject, roles, light copular idiom, and
//! identities that are simply true.
//!
//! Mirrors Validator::validate exactly by going through `validate` itself, so the
//! tags judged are the ones the engine really produces.

use lexicon_grammaticae::validator::ValidationResult;
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

struct Case {
    sentence: &'static str,
    want_flag: bool,
    why: &'static str,
}

const CASES: &[Case] = &[
    // ---- should flag: an identity the taxonomy actively refutes ------------
    Case { sentence: "The dog is a chair.", want_flag: true, why: "organism vs artifact" },
    Case { sentence: "The cat is a table.", want_flag: true, why: "organism vs artifact" },
    Case { sentence: "The car is an animal.", want_flag: true, why: "artifact vs organism" },
    Case { sentence: "The horse is a bicycle.", want_flag: true, why: "organism vs artifact" },
    Case { sentence: "The oak is a hammer.", want_flag: true, why: "plant vs artifact" },
    Case { sentence: "The dog is a cat.", want_flag: true, why: "exclusive mammal kinds" },
    Case { sentence: "The apple is a banana.", want_flag: true, why: "exclusive fruit kinds" },
    Case { sentence: "The whale is a fish.", want_flag: true, why: "a whale is a mammal" },

    // ---- must stay silent: metaphor with a human subject -------------------
    Case { sentence: "The man is a machine.", want_flag: false, why: "idiomatic metaphor" },
    Case { sentence: "My brother is an animal.", want_flag: false, why: "idiomatic metaphor" },
    Case { sentence: "The boy is a rock.", want_flag: false, why: "idiomatic metaphor" },
    Case { sentence: "The teacher is a treasure.", want_flag: false, why: "idiomatic metaphor" },

    // ---- must stay silent: true or unrefuted identities --------------------
    Case { sentence: "The dog is an animal.", want_flag: false, why: "simply true" },
    Case { sentence: "The car is a vehicle.", want_flag: false, why: "simply true" },
    Case { sentence: "The dog is a pet.", want_flag: false, why: "unrecorded, not refuted" },
    Case { sentence: "The chicken is a food.", want_flag: false, why: "true but unrecorded" },
    Case { sentence: "The woman is a doctor.", want_flag: false, why: "a role, not a kind" },
    Case { sentence: "The salmon is a fish.", want_flag: false, why: "simply true" },

    // ---- must stay silent: the shapes the guards exist for -----------------
    Case { sentence: "The dog is not a chair.", want_flag: false, why: "negated" },
    Case { sentence: "The dog is like a chair.", want_flag: false, why: "comparison" },
    Case { sentence: "The dog is the chair.", want_flag: false, why: "definite, not a kind claim" },
    Case { sentence: "The problem is a mystery.", want_flag: false, why: "abstract: no opinion" },
    Case { sentence: "The dog is happy.", want_flag: false, why: "adjective, not a nominal" },
    Case { sentence: "The dog is a blorptangle.", want_flag: false, why: "unknown concept" },
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    let (mut hits, mut misses, mut alarms, mut rejected) = (0, 0, 0, 0);
    for c in CASES {
        let details = validator.validate(c.sentence);
        let flagged = details
            .sense
            .as_ref()
            .is_some_and(|s| !s.violations.is_empty());
        let notes: Vec<String> = details
            .sense
            .as_ref()
            .map(|s| s.violations.clone())
            .unwrap_or_default();

        if !matches!(details.result, ValidationResult::Valid) {
            rejected += 1;
        }
        let tag = match (flagged, c.want_flag) {
            (true, true) => {
                hits += 1;
                "hit         "
            }
            (false, true) => {
                misses += 1;
                "MISS        "
            }
            (true, false) => {
                alarms += 1;
                "FALSE ALARM "
            }
            (false, false) => "silent      ",
        };
        let grammar = if matches!(details.result, ValidationResult::Valid) { "" } else { "  [grammar-rejected]" };
        println!("[{tag}] {:<34} ({}){grammar} {notes:?}", c.sentence, c.why);
    }
    println!("\nhits {hits} | MISSES {misses} | FALSE ALARMS {alarms} | grammar-rejected {rejected}");
}
