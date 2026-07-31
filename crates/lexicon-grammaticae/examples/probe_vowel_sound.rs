// Probe: the a/an rule, across the three copies of `starts_with_vowel_sound`.
//
// The predicate is written out three times — validator.rs:3928,
// decisions/determiner_selector.rs:50, utils/mod.rs:227 — and the copies have
// drifted. Two things are under test:
//
//   1. DEAD EXCEPTIONS. Every copy opens with
//          if matches!(first_char, 'a'|'e'|'i'|'o'|'u') { return true; }
//      and only then consults its lists of vowel-LETTER words that carry a
//      consonant SOUND (university, uniform, europe, one). Those words start
//      with vowel letters, so the early return fires first and the lists below
//      are unreachable. If that reading is right, the engine demands "an
//      university" and REJECTS "A university ...", because check_article_errors
//      feeds grammar_issues, which forces a reject at validator.rs:2275.
//
//   2. DRIFT between copies. The validator's silent-h list has 8 entries;
//      determiner_selector's has 4 (no herb/honorable/hourly/honorary). So the
//      same word can get a vowel sound from the validator and a consonant sound
//      from the generator's determiner selector.
//
// Controls: every suspect is paired with a word that differs in exactly one
// respect. `university` (vowel letter, consonant sound) against `umbrella`
// (vowel letter, vowel sound) — same initial letter, so a difference in verdict
// can only come from the exception list. `herb` (drifted) against `honest`
// (in BOTH lists), so a difference can only come from the drift.

use lexicon_grammaticae::decisions::DeterminerSelector;
use lexicon_grammaticae::{init_patterns, Lexicon, ValidationResult, Validator};
use rand::SeedableRng;

/// What the VALIDATOR's copy returns, read back through the only public path
/// that exposes it: `check_article_errors` complains about exactly one of
/// "a WORD" / "an WORD", and which one it complains about names the verdict.
fn validator_says_vowel(v: &Validator, word: &str) -> Option<bool> {
    let flags_a = !v.validate(&format!("a {word}")).grammar_issues.is_empty();
    let flags_an = !v.validate(&format!("an {word}")).grammar_issues.is_empty();
    match (flags_a, flags_an) {
        (true, false) => Some(true),  // "a" rejected => vowel sound
        (false, true) => Some(false), // "an" rejected => consonant sound
        _ => None,                    // no opinion / contradictory
    }
}

/// What the DETERMINER SELECTOR's copy returns. `select_article_for_word`
/// answers "an" only on a vowel sound; on a consonant sound it picks randomly
/// between "a" and "the", so several draws settle it.
fn selector_says_vowel(d: &DeterminerSelector, word: &str) -> bool {
    let mut rng = rand::rngs::StdRng::seed_from_u64(0xA11CE);
    (0..64).any(|_| d.select_article_for_word(Some(word), &mut rng) == "an")
}

/// (word, correct answer, why it is here)
const CASES: &[(&str, bool, &str)] = &[
    // ── vowel letter + CONSONANT sound: the supposedly-dead u-list ──────────
    ("university", false, "suspect: 'yoo' sound, on the u-list"),
    ("uniform", false, "suspect: 'yoo' sound, on the u-list"),
    ("union", false, "suspect: 'yoo' sound, on the u-list"),
    ("umbrella", true, "CONTROL: same initial 'u', genuine vowel sound"),
    ("understanding", true, "CONTROL: same initial 'u', genuine vowel sound"),
    // ── vowel letter + consonant sound: the eu-list ─────────────────────────
    ("europe", false, "suspect: 'yoo' sound, on the eu-list"),
    ("euphemism", false, "suspect: 'yoo' sound, on the eu-list"),
    ("evening", true, "CONTROL: same initial 'e', genuine vowel sound"),
    // ── vowel letter + consonant sound: the one-list ────────────────────────
    ("one", false, "suspect: 'wun' sound, has its own check"),
    ("once", false, "suspect: 'wuns' sound, has its own check"),
    ("orange", true, "CONTROL: same initial 'o', genuine vowel sound"),
    // ── silent h: where the two live copies DRIFTED ─────────────────────────
    ("herb", true, "suspect: silent h, validator-only list entry"),
    ("honorable", true, "suspect: silent h, validator-only list entry"),
    ("hourly", true, "suspect: silent h, validator-only list entry"),
    ("honest", true, "CONTROL: silent h, in BOTH lists"),
    ("hour", true, "CONTROL: silent h, in BOTH lists"),
    ("house", false, "CONTROL: pronounced h, in neither list"),
    // ── plain baselines, no exception involved ──────────────────────────────
    ("apple", true, "CONTROL: plain vowel"),
    ("cat", false, "CONTROL: plain consonant"),
];

/// Real sentences the engine should accept. Each pairs a suspect article with a
/// control sentence that differs only in the noun.
const SENTENCES: &[(&str, &str)] = &[
    ("A university opened.", "An apple fell."),
    ("A uniform arrived.", "An orange fell."),
    ("A european city grew.", "An evening passed."),
    ("An hour passed.", "A house burned."),
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);
    let d = DeterminerSelector::new();

    println!("=== the predicate, as each live copy answers it ===");
    println!(
        "{:<14} {:>7} {:>10} {:>10}  {}",
        "word", "correct", "validator", "selector", "note"
    );
    let (mut val_wrong, mut sel_wrong, mut diverge) = (0, 0, 0);
    for (word, correct, note) in CASES {
        let vs = validator_says_vowel(&v, word);
        let ss = selector_says_vowel(&d, word);
        let vs_str = match vs {
            Some(true) => "vowel",
            Some(false) => "consonant",
            None => "—",
        };
        let vbad = vs.is_some_and(|b| b != *correct);
        let sbad = ss != *correct;
        if vbad {
            val_wrong += 1;
        }
        if sbad {
            sel_wrong += 1;
        }
        if vs.is_some_and(|b| b != ss) {
            diverge += 1;
        }
        println!(
            "{:<14} {:>7} {:>10}{} {:>10}{}  {}",
            word,
            if *correct { "vowel" } else { "cons" },
            vs_str,
            if vbad { "*" } else { " " },
            if ss { "vowel" } else { "consonant" },
            if sbad { "*" } else { " " },
            note
        );
    }
    println!("\n  * = wrong.  validator wrong: {val_wrong}/{}, selector wrong: {sel_wrong}/{}, copies disagree on: {diverge}",
             CASES.len(), CASES.len());

    println!("\n=== the consequence: whole sentences on the main validate() path ===");
    for (suspect, control) in SENTENCES {
        for (label, s) in [("suspect", suspect), ("control", control)] {
            let det = v.validate(s);
            let ok = matches!(det.result, ValidationResult::Valid);
            println!(
                "  [{label}] {:<26} {}",
                s,
                if ok { "VALID".to_string() } else { format!("REJECT  {:?}", det.grammar_issues) }
            );
        }
    }
}
