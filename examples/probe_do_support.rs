// Probe: "He did not the bread." validates (quarantined as
// do-support-without-main-verb). A do-form operator followed by "not" needs a
// base verb after it; nothing enforces that, so the string falls into a
// phasal-verb pattern whose VerbPast+Adverb slots "did"/"not" happen to fill.
//
// The trap here is that "do" is ALSO an ordinary lexical verb — "he did the
// work", "she does the dishes" are perfectly good and have exactly the shape
// the check must not touch. What distinguishes them is the negation: with "not"
// present the do-form is an operator, and an operator requires a following base
// verb ("he did not DO the work"). Controls below cover the lexical use, the
// elliptical use ("he did not."), inverted questions, and adverb interposition.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let cases: &[(&str, bool, &str)] = &[
        // (label, should_be_valid, sentence)
        // A. The bug: operator + not, no main verb.
        ("A-BAD     ", false, "He did not the bread."),
        ("A-BAD2    ", false, "She does not the book."),
        ("A-BAD3    ", false, "They do not the work."),
        ("A-fix     ", true, "He did not eat the bread."),
        // B. LEXICAL "do" — no negation, so the do-form is the main verb.
        ("B-control ", true, "He did the work."),
        ("B-control2", true, "She does the dishes."),
        ("B-control3", true, "They do the work."),
        // C. Negated lexical "do" — needs the operator AND the main verb.
        ("C-control ", true, "He did not do the work."),
        // D. Adverb interposition between "not" and the verb.
        ("D-control ", true, "He did not really eat the bread."),
        // E. Inverted question — the subject sits between operator and verb.
        ("E-control ", true, "Did he eat the bread?"),
        ("E-control2", true, "Did he not eat the bread?"),
        // F. Ellipsis — nothing follows at all.
        ("F-control ", true, "He did not."),
    ];

    let mut wrong = 0;
    for &(label, want, s) in cases {
        let d = v.validate(s);
        let got = v.is_valid(s);
        let mark = if got == want {
            "  "
        } else {
            wrong += 1;
            "<<"
        };
        println!("{mark} {label} want={want:<5} got={got:<5} {s:?}");
        println!("       tags={:?}", d.tags);
        if got {
            println!("       matched={:?}", &d.matched_patterns);
        }
    }
    println!("\n{wrong} case(s) disagree with the intended verdict");
}
