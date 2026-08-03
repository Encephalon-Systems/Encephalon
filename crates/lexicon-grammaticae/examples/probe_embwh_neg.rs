//! The precision side of the embedded-wh wave.
//!
//! `examples/probe_embedded_wh.rs` measures what the engine wrongly REJECTS.
//! This one measures what it would wrongly ACCEPT once those rejects are fixed,
//! because the generated-corpus ratchet cannot see over-acceptance and a
//! pattern wave is exactly how over-acceptance gets in.
//!
//! Every case is a minimal pair: one word away from a sentence that must keep
//! validating. That pairing is what makes a leak attributable — a bad sentence
//! accepted alongside a good one that also fails tells you the family is broken,
//! not that a constraint is missing.
//!
//! **Run it twice**: once with `patterns/embedded_wh_crossed.rs` loaded and once
//! with its `load` call commented out. Only a leak that appears in the first run
//! and not the second belongs to the wave. Three of these leak either way and
//! are pre-existing (they pass on `trailing_adjunct`, a fallback); the fourth,
//! "Do you know what my name are?", was introduced by the wave and closed by
//! `Validator::check_embedded_copula_agreement`.
//!
//! `cargo probe probe_embwh_neg`

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // (ungrammatical, the grammatical sentence it is one edit away from)
    let pairs = [
        ("I know where he live.", "I know where he lives."),
        ("The man know what he wants.", "The man knows what he wants."),
        ("I know what the man want.", "I know what the man wants."),
        ("Nobody know what happened.", "Nobody knows what happened."),
        ("Do you know what my name are?", "Do you know what my name is?"),
        ("Do you knows what my name is?", "Do you know what my name is?"),
        ("She know where the dog is.", "She knows where the dog is."),
        ("I knows where he lives.", "I know where he lives."),
        ("Nobody knows what happen.", "Nobody knows what happens."),
        ("I know where him lives.", "I know where he lives."),
        ("Did you know what the man wants?", "Did you know what the man wanted?"),
    ];

    let mut leaks = 0;
    for (bad, good) in pairs {
        let b = v.is_valid(bad);
        let g = v.is_valid(good);
        if b {
            leaks += 1;
        }
        println!(
            "{:>8}  {bad:<38} | good {}",
            if b { "LEAK" } else { "reject" },
            if g { "ok" } else { "ALSO REJECTS" }
        );
    }
    println!("\n{leaks} leak(s)");
}
