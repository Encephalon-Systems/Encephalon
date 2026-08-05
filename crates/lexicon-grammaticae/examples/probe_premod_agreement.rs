//! Does a PREMODIFIED plural subject still get its agreement checked?
//!
//! Raised while fixing rule 0-modfr and never settled: "Free men fights
//! bravely." looked like it validated. That reading came from a bogus CLI
//! invocation, so it proves nothing — this probe settles it properly.
//!
//! The question is narrow and precise. Agreement between a bare subject and its
//! verb is well covered. What is NOT obviously covered is a subject with a
//! premodifier in front of it, because the agreement walk has to look THROUGH
//! the modifier to find the head — and rule 0-modfr has just made that shape
//! considerably more common by turning clause-initial participles into
//! premodifiers.
//!
//! Every disagreeing case is paired with its agreeing control, so a row that
//! says ACCEPTED is a leak by construction rather than by eyeball.
//!
//! `cargo probe probe_premod_agreement`

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // (must REJECT — subject and verb disagree, must ACCEPT — the control)
    let pairs = [
        ("Men fights bravely.", "Men fight bravely."),
        ("The men fights bravely.", "The men fight bravely."),
        ("Free men fights bravely.", "Free men fight bravely."),
        ("The free men fights bravely.", "The free men fight bravely."),
        ("Brave men fights.", "Brave men fight."),
        ("Dogs sees the man.", "Dogs see the man."),
        ("The dog see the man.", "The dog sees the man."),
        // the shape rule 0-modfr just made common
        ("Freed slaves builds the church.", "Freed slaves built the church."),
        ("Enslaved people works the fields.", "Enslaved people worked the fields."),
        ("Rose petals covers the path.", "Rose petals covered the path."),
    ];

    let mut leaks = 0;
    let mut false_rejects = 0;
    println!("  {:<38} {:<10}   {:<34} {}", "MUST REJECT", "verdict", "CONTROL", "verdict");
    for (bad, good) in pairs {
        let bad_ok = v.is_valid(bad);
        let good_ok = v.is_valid(good);
        if bad_ok {
            leaks += 1;
        }
        if !good_ok {
            false_rejects += 1;
        }
        println!(
            "  {:<38} {:<10}   {:<34} {}",
            bad,
            if bad_ok { "ACCEPTED!" } else { "rejected" },
            good,
            if good_ok { "ok" } else { "REJECTED!" }
        );
    }
    println!("\n{leaks} leak(s), {false_rejects} false reject(s) of {} pairs", pairs.len());

    // ---- how general is the bare intransitive false reject? ----
    println!("\n=== Adj + plural noun + plural verb, nothing after ===");
    for s in [
        "Brave men fight.", "Young children play.", "Old dogs sleep.",
        "Tall women run.", "Free men fight.", "Brave men fought.",
        "The brave men fight.", "Men fight.", "Brave men fight hard.",
    ] {
        println!("  {:<28} {}", s, if v.is_valid(s) { "ok" } else { "REJECTED" });
    }
}
