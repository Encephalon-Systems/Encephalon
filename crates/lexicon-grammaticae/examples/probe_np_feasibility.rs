//! Is factoring noun phrases into a constituent actually WORKABLE?
//!
//! `probe_np_compression` says 104k patterns are 14.8k constructions once a
//! noun phrase is one slot — a 7x cut that deletes nothing. That is the prize.
//! This asks the question that decides whether it can be collected, because the
//! `Slot::sub` / `add_subpattern` machinery exists but **no pattern module uses
//! it**, so nothing has ever exercised it on a real grammar.
//!
//! Two things have to hold, and the second is the one that matters:
//!
//!   1. a composed pattern matches what its enumerated twins matched;
//!   2. **agreement still fires through the composed span.** The matcher's
//!      agreement walk reads flat slots to find the subject and its verb. If a
//!      subject hidden inside an NP sub-pattern is invisible to it, factoring
//!      would silently accept "The dogs runs." — trading 7x size for the
//!      precision the engine was built to have. That is not a trade worth
//!      making, so this probe reports it as a BLOCKER rather than a detail.
//!
//! `cargo probe probe_np_feasibility`

use lexicon_grammaticae::lexicon::{Category, PatternPurpose, Slot, WordType};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    use WordType::*;
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);

    // A minimal noun-phrase grammar, stated ONCE.
    for (name, slots) in [
        ("np_det_noun", vec![Determiner, NounSg]),
        ("np_det_nounpl", vec![Determiner, NounPl]),
        ("np_det_adj_noun", vec![Determiner, Adjective, NounSg]),
        ("np_det_adj_nounpl", vec![Determiner, Adjective, NounPl]),
        ("np_proper", vec![ProperNoun]),
        ("np_pron", vec![PronounSubj]),
    ] {
        let s: Vec<Slot> = slots.into_iter().map(Slot::req).collect();
        lexicon.add_subpattern(Category::NounPhrase, name, s);
    }

    // One composed clause standing in for a whole enumerated family:
    // NP + past verb + NP, which the flat modules spell out dozens of times.
    lexicon.add_pattern_with_purpose(
        "np_composed_svo",
        vec![
            Slot::sub(Category::NounPhrase),
            Slot::req(VerbPast),
            Slot::sub(Category::NounPhrase),
        ],
        PatternPurpose::Sentence,
    );
    // And a present-tense pair, which is where agreement can be tested at all
    // (VerbPast is number-neutral, so it can never expose the problem).
    lexicon.add_pattern_with_purpose(
        "np_composed_svo_sg",
        vec![
            Slot::sub(Category::NounPhrase),
            Slot::req(VerbSg),
            Slot::sub(Category::NounPhrase),
        ],
        PatternPurpose::Sentence,
    );
    lexicon.add_pattern_with_purpose(
        "np_composed_svo_pl",
        vec![
            Slot::sub(Category::NounPhrase),
            Slot::req(VerbPl),
            Slot::sub(Category::NounPhrase),
        ],
        PatternPurpose::Sentence,
    );

    let validator = Validator::new(&lexicon);
    println!("{} patterns (+3 composed, +6 NP sub-patterns)\n", lexicon.patterns.len());

    println!("=== 1. does a composed pattern match? ===");
    let mut matched_by_composition = 0;
    for s in [
        "The boy saw the man.",
        "The old boy saw the tall man.",
        "The dogs chased the cat.",
    ] {
        let d = validator.validate(s);
        let via = d.matched_patterns.iter().any(|p| p.starts_with("np_composed"));
        if via {
            matched_by_composition += 1;
        }
        println!(
            "{}  {s:<34} {:?}",
            if via { "  ok  " } else { " MISS " },
            d.matched_patterns.iter().take(3).collect::<Vec<_>>()
        );
    }

    println!("\n=== 2. does AGREEMENT survive the composition? ===");
    // Each pair differs only in the verb's number. The good one must validate
    // and the bad one must not; if BOTH validate, the subject inside the NP is
    // invisible to the agreement walk and factoring is unsafe as it stands.
    let mut leaks = 0;
    for (good, bad) in [
        ("The dog sees the man.", "The dog see the man."),
        ("The dogs see the man.", "The dogs sees the man."),
        ("The old dog sees the man.", "The old dog see the man."),
    ] {
        let g = validator.is_valid(good);
        let b = validator.is_valid(bad);
        if b {
            leaks += 1;
        }
        println!(
            "{}  good={:<5} bad={:<5}  {bad}",
            if b { " LEAK " } else { "  ok  " },
            g,
            b
        );
    }

    println!("\n--- verdict ---");
    println!("composed matches: {matched_by_composition}/3");
    if leaks > 0 {
        println!(
            "AGREEMENT LEAKS: {leaks}/3 — a subject inside a composed NP is not\n\
             reachable by the agreement walk. Factoring the grammar this way\n\
             would buy 7x size at the cost of the precision ratchet, so the walk\n\
             has to learn to descend into sub-spans FIRST."
        );
    } else {
        println!("agreement holds through composition — the migration is unblocked.");
    }
}
