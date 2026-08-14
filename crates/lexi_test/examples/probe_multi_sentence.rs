//! Can a turn be split into sentences before the engine judges it?
//!
//! CLAUDE.md records the reject that motivates this: typing
//! "I am interested. Where does my name originate?" at lexi_test validates the
//! WHOLE string as one sentence and rejects it. Arguably correct — it is not
//! one sentence — but it makes the REPL punish ordinary typing, and it poisons
//! the agreement tally, because a turn the engine must always reject is a data
//! point about nothing.
//!
//! Before wiring `utils::split_sentences` into the turn loop, measure it. Two
//! things have to hold, and only one is obvious:
//!
//!   1. multi-sentence turns split, and each part validates on its own;
//!   2. single-sentence turns are UNCHANGED — same count, same verdict. A
//!      splitter that fragments ordinary input would be worse than the bug,
//!      since every turn goes through it.
//!
//! The traps are abbreviations ("Jr.", "U.S.", "Dr."), decimals, and initials,
//! where a full stop is not a terminator. Each is paired with a control that
//! differs only in the abbreviation.
//!
//! `cargo run --release -p lexi_test --example probe_multi_sentence`

use lexicon_grammaticae::{utils::split_sentences, Validator};

fn main() {
    let lexicon = lexi_test::engine();
    let validator = Validator::new(&lexicon);

    // (input, how many sentences it really contains)
    let cases: &[(&str, usize)] = &[
        // ---- genuinely multi-sentence: the reported bug and its kin ----
        ("I am interested. Where does my name originate?", 2),
        ("My name is Joey. What is my name?", 2),
        ("Hello. How are you?", 2),
        ("I like bread. I like cheese. I like wine.", 3),
        ("Stop! Look at that.", 2),
        ("Really? I did not know that.", 2),
        // ---- single sentences that must NOT be split ----
        ("What is my name?", 1),
        ("He died in 2001.", 1),
        ("The answer is 3.14 exactly.", 1),
        ("Martin Luther King Jr. died in 1968.", 1),
        ("She works for the U.S. government.", 1),
        ("Dr. King spoke there.", 1),
        ("Franklin D. Roosevelt was president.", 1),
        // An ellipsis is not an abbreviation — its periods are all trailing,
        // with no letter after one — so it still closes a sentence. Both halves
        // validate, so this is a gain rather than a loss.
        ("I waited... then I left.", 2),
    ];

    let mut wrong = 0;
    for (input, want) in cases {
        let parts = split_sentences(input);
        let ok = parts.len() == *want;
        if !ok {
            wrong += 1;
        }
        println!(
            "{} {} part(s), want {want}   {input}",
            if ok { "  ok  " } else { " SPLIT " },
            parts.len()
        );
        if !ok {
            for p in &parts {
                println!("           · {p}");
            }
        }
    }

    // The point of splitting: each part is judged on its own, and a turn the
    // engine could only ever reject as a whole becomes several honest verdicts.
    println!("\n=== verdicts, whole turn vs per sentence ===");
    for (input, _) in cases {
        let whole = validator.is_valid(input);
        let parts = split_sentences(input);
        let each: Vec<bool> = parts.iter().map(|p| validator.is_valid(p)).collect();
        let gained = !whole && each.iter().all(|v| *v) && parts.len() > 1;
        println!(
            "{} whole={:<5} parts={:?}  {input}",
            if gained { " GAIN " } else { "      " },
            whole,
            each
        );
    }

    println!("\n{wrong} case(s) split wrongly");
}
