//! A determiner-less premodified subject loses the clause's verb.
//!
//! `Brave men arrived.` resolves `brave/VerbBase men/NounPl arrived/VerbPast`
//! and rejects: `brave` is verb-primary ("to brave the storm"), so the clause
//! reads as an imperative with object `men` and the real predicate is stranded.
//!
//! It LOOKS like the two-errors-blocking-each-other shape CLAUDE.md warns
//! about, and the first pass here recorded it as one — `Brave men fight.` shows
//! `fight` nominalized as well. That was the probe's own fault: `fight` is a
//! homograph, so the frame manufactured a second error. `Brave men arrived.`
//! rejects with the follower tagged CORRECTLY, which proves the opener is the
//! whole fault. Pick a frame that cannot confound the thing being measured.
//!
//! Rule 0-np already repairs exactly this — promote the phrase head, then
//! promote the follower — but is gated on a DETERMINER, so `The brave men
//! fight.` is fine and the bare version is not. Rule 0-modfr has just made bare
//! premodified subjects considerably more common.
//!
//! This probe measures HOW WIDE the family is before anything is designed, and
//! pairs every case with its determiner twin, which is the control: the twin
//! differs in exactly one token and already resolves correctly, so a row where
//! the twin passes and the bare form fails is a missing rule by construction
//! rather than a word that is simply registered wrong.
//!
//! `cargo probe probe_bare_premod`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator};

/// Adjectives that ALSO carry a verb reading, which is what makes the bare
/// premodifier ambiguous. Verbs load first, so each of these is verb-primary.
const ADJ_VERBS: &[&str] = &[
    "brave", "free", "clean", "dry", "empty", "warm", "cool", "calm", "slow",
    "secure", "humble", "idle", "level", "right", "round", "sound", "stable",
    "tame", "thin", "wet", "blunt", "dull", "narrow", "clear", "close", "firm",
    "just", "light", "open", "quiet", "ready", "safe", "smooth", "steady",
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // The frame keeps everything but the adjective fixed. The follower is
    // `arrived`, which has NO noun reading — chosen deliberately after a first
    // pass used `fight` and confounded the measurement: `fight` nominalizes,
    // so every row showed two errors and the width could not be read off. With
    // a clean follower the remaining fault is the opener alone.
    println!("=== bare premodifier vs its determiner twin ===");
    println!("  {:<10} {:<9} {:<9}  {}", "word", "bare", "the-twin", "tags of the bare form");
    let mut broken = Vec::new();
    for w in ADJ_VERBS {
        let bare = format!("{} men arrived.", cap(w));
        let twin = format!("The {w} men arrived.");
        let bare_ok = v.is_valid(&bare);
        let twin_ok = v.is_valid(&twin);
        if !bare_ok && twin_ok {
            broken.push(*w);
        }
        let (ws, tags) = resolve_like_validator(&lexicon, &bare);
        let shown: Vec<String> = ws
            .iter()
            .zip(&tags)
            .map(|(x, t)| format!("{x}/{t:?}"))
            .collect();
        println!(
            "  {:<10} {:<9} {:<9}  {}",
            w,
            if bare_ok { "ok" } else { "REJECT" },
            if twin_ok { "ok" } else { "REJECT" },
            shown.join(" ")
        );
    }
    println!(
        "\n{} of {} break ONLY without the determiner: {}",
        broken.len(),
        ADJ_VERBS.len(),
        broken.join(", ")
    );

    // ---- is the follower implicated at all? ----
    // The control that settles it: `arrived` and `fought` have no noun reading
    // and are tagged right, and those sentences STILL reject. So the opener is
    // the entire fault, and `fight` merely adds a second, separate error.
    println!("\n=== is the follower implicated? (it is not) ===");
    for s in ["Brave men fought.", "Brave men arrived.", "Brave men fight.", "Brave men win."] {
        let (ws, tags) = resolve_like_validator(&lexicon, s);
        let shown: Vec<String> =
            ws.iter().zip(&tags).map(|(x, t)| format!("{x}/{t:?}")).collect();
        println!(
            "  {:<24} {:<8}  {}",
            s,
            if v.is_valid(s) { "ok" } else { "REJECT" },
            shown.join(" ")
        );
    }

    // ---- controls that must NOT change when this is fixed ----
    // A real imperative with a bare-noun object has the SAME tag sequence as
    // the bug, which is what makes the guard hard: "Free the slaves." and
    // "Brave men fight." differ only in whether a predicate follows.
    println!("\n=== controls: genuine imperatives, and NPs that are whole utterances ===");
    for s in [
        "Free the slaves.",
        "Clean the room.",
        "Open the door quickly.",
        "Empty the box.",
        "The safe place",
        "A Free Man in New York",
        "Free men",
    ] {
        let (ws, tags) = resolve_like_validator(&lexicon, s);
        let shown: Vec<String> =
            ws.iter().zip(&tags).map(|(x, t)| format!("{x}/{t:?}")).collect();
        println!(
            "  {:<26} {:<8}  {}",
            s,
            if v.is_valid(s) { "ok" } else { "REJECT" },
            shown.join(" ")
        );
    }
}

fn cap(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
