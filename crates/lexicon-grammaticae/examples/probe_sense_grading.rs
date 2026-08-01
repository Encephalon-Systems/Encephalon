// Probe: does the sense checker distinguish odd from wrong?
//
// The selectional checks were binary. "The dog ate the bone." and "The dog ate
// the theorem." both scored 1.00, because the concreteness gate deliberately
// skips abstract objects — that gate is what lets "devour a book" and "eat your
// words" survive, and removing it took corpus false positives from 1 back to 34
// the last time anyone tried.
//
// So the grading is additive: a NOTE lowers plausibility and never flips the
// verdict. Three bands, and every row below is labelled with the one it belongs
// in, so a regression that promotes a note into a violation is visible:
//
//   1.00  fine            — the right kind of thing
//   0.55  odd, not wrong  — abstract object, note attached, still plausible
//   <0.5  wrong           — a violation, rejected as before

use lexicon_grammaticae::{init_patterns, resolve_like_validator, CoherenceChecker, Lexicon};

/// (sentence, expected band)
#[derive(PartialEq, Debug)]
enum Band {
    Fine,
    Odd,
    Wrong,
}
use Band::*;

const CASES: &[(&str, Band)] = &[
    // Canonical objects — must stay silent. These are the ones an over-eager
    // similarity threshold flagged: Wu-Palmer is depth-sensitive, so canonical
    // objects in shallow parts of the taxonomy scored low and drew misgivings
    // they had not earned.
    ("The dog ate the bone.", Fine),
    ("The dog ate the meat.", Fine),
    ("The man drank the water.", Fine),
    ("The man read the book.", Fine),
    ("The horse ate the grass.", Fine),
    // UNCLASSIFIED is not abstract. "pill" is in neither the field map nor the
    // taxonomy, and reading that silence as abstractness produced the note
    // "'pill' is abstract" — which is simply false. The note now requires
    // POSITIVE evidence (coherence::is_abstract), so an unknown word draws
    // nothing at all, which is the honest answer.
    ("He swallowed the pill.", Fine),
    ("The man poured the water.", Fine),
    ("She buttoned the shirt.", Fine),
    // Abstract objects — odd, not wrong. Never rejected: metaphor lives here.
    ("The dog ate the theorem.", Odd),
    ("The man drank the idea.", Odd),
    ("The man digested the argument.", Odd),
    // Concrete objects of the wrong kind — genuine violations, as before.
    ("The dog ate the wrench.", Wrong),
    ("The man read the rock.", Wrong),
    ("The man poured the wrench.", Wrong),
];

fn main() {
    let mut lx = Lexicon::new();
    lx.load_all();
    init_patterns(&mut lx);
    let checker = CoherenceChecker::new();

    let mut wrong = 0;
    for (sentence, want) in CASES {
        let (words, tags) = resolve_like_validator(&lx, sentence);
        let (band, detail) = match checker.check_tagged(&words, &tags) {
            None => (Fine, "(unjudged)".to_string()),
            Some(r) if !r.plausible => (Wrong, format!("{:.2} {:?}", r.plausibility, r.violations)),
            Some(r) if !r.notes.is_empty() => {
                (Odd, format!("{:.2} note: {}", r.plausibility, r.notes.join("; ")))
            }
            Some(r) => (Fine, format!("{:.2}", r.plausibility)),
        };
        let ok = band == *want;
        if !ok {
            wrong += 1;
        }
        println!(
            "  {} {:<30} {:?}  {}",
            if ok { "  " } else { "->" },
            sentence,
            band,
            detail
        );
    }

    println!("\n=== {wrong} of {} in the wrong band ===", CASES.len());
    println!("A note must never make a sentence implausible: notes floor at 0.55,");
    println!("and `plausible` is `plausibility > 0.5`.");
}
