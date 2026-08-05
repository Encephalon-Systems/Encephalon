//! wh-word + fronted PP + copula + subject.
//!
//!     What to the Slave Is the Fourth of July?
//!     "What, to the American slave, is your Fourth of July?
//!
//! Surfaced by `probe_log_triage` on a live `:read` of the corpus. The question
//! this probe answers is the one that must always come first: is this a MISSING
//! PATTERN or a MIS-TAGGED word? A recurring tag sequence is equally consistent
//! with both, and authoring patterns over a tagging bug bakes the bug in.
//!
//! Each case is paired with a control differing in ONE thing — the fronted PP —
//! so if the control validates and the case does not, the PP is the whole story
//! and the tags are exonerated.
//!
//! `cargo probe probe_wh_pp_copula`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // (sentence, control with the fronted PP removed)
    let pairs = [
        ("What to the slave is the Fourth of July?", "What is the Fourth of July?"),
        ("What, to the American slave, is your Fourth of July?", "What is your Fourth of July?"),
        ("What to the reader is the point of this?", "What is the point of this?"),
        ("Who to the jury is the guilty man?", "Who is the guilty man?"),
        ("What in this country is the law?", "What is the law?"),
    ];

    println!("=== case vs control (control drops ONLY the fronted PP) ===");
    for (case, control) in pairs {
        let c_ok = v.is_valid(case);
        let k_ok = v.is_valid(control);
        println!(
            "  {:<8} {:<52}\n  {:<8} {}",
            if c_ok { "ok" } else { "REJECT" },
            case,
            if k_ok { "  ok" } else { "  REJECT" },
            control
        );
    }

    println!("\n=== tags (is any word mis-read?) ===");
    for s in [
        "What to the slave is the Fourth of July?",
        "What is the Fourth of July?",
        "What in this country is the law?",
    ] {
        let (ws, tags) = resolve_like_validator(&lexicon, s);
        let shown: Vec<String> =
            ws.iter().zip(&tags).map(|(w, t)| format!("{w}/{t:?}")).collect();
        println!("  {s}\n    {}", shown.join(" "));
    }

    // GAP A, isolated. The control "What is the Fourth of July?" ALSO rejects,
    // so the fronted PP is not the whole story. What separates it from the
    // passing "What is the law?" is a PP POSTMODIFIER on the complement noun
    // phrase — and that is one of the commonest question shapes in English.
    println!("\n=== gap A: wh + copula + NP with a PP postmodifier ===");
    for s in [
        "What is the law?",
        "What is the point?",
        "What is the point of this?",
        "What is the capital of France?",
        "Who is the king of England?",
        "What is the name of the book?",
        "What is the Fourth of July?",
        "Where is the edge of the map?",
        "Who is the author of this book?",
    ] {
        println!("  {:<8} {}", if v.is_valid(s) { "ok" } else { "REJECT" }, s);
    }

    // Does the same PP-postmodified NP work in a DECLARATIVE? This decides
    // whether the fault is the NOUN PHRASE (no PP-postmodifier shape exists in
    // patterns/noun_phrase.rs) or the QUESTION FRAME.
    println!("\n=== the same NP in a declarative ===");
    for s in [
        "The capital of France is Paris.",
        "The king of England arrived.",
        "The name of the book is long.",
        "Paris is the capital of France.",
    ] {
        println!("  {:<8} {}", if v.is_valid(s) { "ok" } else { "REJECT" }, s);
    }

    // A fronted PP before a DECLARATIVE copula already works, which localizes
    // the gap to the interrogative: if the same adjunct is fine in a statement,
    // nothing about the PP itself is unparseable.
    println!("\n=== the same fronted PP in a declarative (does the adjunct parse at all?) ===");
    for s in [
        "To the slave the Fourth of July is a mockery.",
        "In this country the law is clear.",
        "The Fourth of July is a mockery to the slave.",
    ] {
        println!("  {:<8} {}", if v.is_valid(s) { "ok" } else { "REJECT" }, s);
    }
}
