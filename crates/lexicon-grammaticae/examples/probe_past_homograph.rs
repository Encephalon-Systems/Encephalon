// Bug hunt: past-tense verbs that are also nouns, in unambiguous verb position.
//
// Found via probe_bughunt: "The child saw an elephant." is REJECTED because
// `saw` tags NounSg (the cutting tool), leaving the sentence with no predicate.
// The slot is unambiguous — Det + Noun + ___ + Det + Noun — so anything that
// tags as a noun here is a tagger bug, not an ambiguity the grammar can excuse.
//
// Control: each candidate is paired with `opened`, a pure verb with no noun
// homograph, in the identical frame. If the control tags VerbPast and the
// candidate does not, the frame is exonerated and the word is at fault.

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, ValidationResult, Validator, WordType};

/// Past-tense verbs that are ALSO common nouns.
///
/// NB `spoke` stays on this list but is expected to reject: "The child spoke
/// the ball." is genuinely bad English — `speak` is intransitive here and the
/// object trips check_intransitive_object, correctly. That is a bad FRAME, not
/// an engine bug, and the row is kept so the distinction stays visible.
const CANDIDATES: &[&str] = &[
    "saw", "felt", "left", "rose", "fell", "hit", "cut", "set", "put", "read",
    "spoke", "drove", "bore", "broke", "held", "found", "made", "drew", "grew",
    "led", "meant", "wore", "ran", "sank", "struck", "swung", "shot", "flew",
];

/// Pure verbs with no noun homograph — the control.
const CONTROLS: &[&str] = &["opened", "carried", "wanted", "finished"];

fn frame(v: &str) -> String {
    format!("The child {v} the ball.")
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    println!("=== control frame (must all be VerbPast + VALID) ===");
    for c in CONTROLS {
        let s = frame(c);
        let (w, t) = resolve_like_validator(&lexicon, &s);
        let idx = w.iter().position(|x| x == c).unwrap();
        let ok = matches!(v.validate(&s).result, ValidationResult::Valid);
        println!("  {:<10} {:?}   {}", c, t[idx], if ok { "VALID" } else { "REJECT" });
    }

    println!("\n=== candidates: past-tense verb in unambiguous verb slot ===");
    let mut bad = Vec::new();
    for c in CANDIDATES {
        let s = frame(c);
        let (w, t) = resolve_like_validator(&lexicon, &s);
        let Some(idx) = w.iter().position(|x| x == c) else { continue };
        let tag = t[idx].clone();
        let ok = matches!(v.validate(&s).result, ValidationResult::Valid);
        // VerbPl included: the missing-verb promotion in rule 0-np restores the
        // base/plural form, not the past — the point is that the clause HAS a
        // predicate, not which finite form it lands on.
        let is_verb = matches!(
            tag,
            WordType::VerbPast | WordType::VerbBase | WordType::VerbSg | WordType::VerbPl
        );
        if !is_verb || !ok {
            bad.push((*c, tag.clone(), ok));
        }
        println!(
            "  {:<8} {:<12?} {}{}",
            c,
            tag,
            if ok { "VALID " } else { "REJECT" },
            if !is_verb { "   <-- tagged as a non-verb" } else { "" }
        );
    }

    println!("\n=== summary ===");
    println!("  {} of {} candidates mis-tag or reject:", bad.len(), CANDIDATES.len());
    for (c, tag, ok) in &bad {
        println!("    {c:<8} {tag:?}  {}", if *ok { "valid anyway" } else { "REJECTED" });
    }
}
