// Bug hunt: the verdict must not depend on punctuation the tokenizer strips.
//
// `split_words` trims `, . ! ? ; : " ' ( )` from the edge of every token, so
// wrapping a word in quotes or parentheses cannot change the tags the engine
// resolves. Anything that DOES change the verdict is therefore reading the raw
// sentence instead of the tokenized words — the exact rule CLAUDE.md states as
// "anything that resolves text must mirror Validator::validate exactly".
//
// This is a property probe, not a battery of hand-picked cases: it takes base
// sentences, applies transformations that are provably tag-neutral, and reports
// every pair whose TAGS agree but whose VERDICT does not. Each report is a bug
// by construction — the control is built into the pairing.

use lexicon_grammaticae::{
    init_patterns, resolve_like_validator, Lexicon, ValidationResult, Validator,
};

/// Sentences to perturb. Deliberately a mix: article + vowel-sound noun (where
/// the known article check lives), article + consonant, and article-free
/// sentences that should be immune.
const BASES: &[&str] = &[
    "An hour passed.",
    "An apple fell.",
    "An orange rolled away.",
    "An honest man spoke.",
    "A house burned.",
    "A university opened.",
    "The dog barked.",
    "She waited quietly.",
    "The man ate an apple.",
    "The woman found an heir.",
    "He bought a uniform.",
    "The child saw an elephant.",
];

/// Tag-neutral rewrites: each wraps the word at `idx` in punctuation that
/// `split_words` strips from token edges.
fn variants(sentence: &str) -> Vec<(String, String)> {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut out = Vec::new();
    for idx in 0..words.len() {
        for (label, open, close) in [
            ("double-quoted", "\"", "\""),
            ("single-quoted", "'", "'"),
            ("parenthesized", "(", ")"),
        ] {
            let mut w = words.clone();
            let orig = w[idx];
            // Keep any sentence-final period OUTSIDE the wrapper so the variant
            // stays a well-formed sentence.
            let (core, tail) = match orig.strip_suffix('.') {
                Some(c) => (c, "."),
                None => (orig, ""),
            };
            let wrapped = format!("{open}{core}{close}{tail}");
            w[idx] = &wrapped;
            out.push((format!("{label} word {idx} ({core})"), w.join(" ")));
        }
    }
    out
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mut checked = 0usize;
    let mut tag_diffs = 0usize;
    let mut bugs: Vec<String> = Vec::new();

    for base in BASES {
        let (bw, bt) = resolve_like_validator(&lexicon, base);
        let base_ok = matches!(v.validate(base).result, ValidationResult::Valid);

        for (label, variant) in variants(base) {
            checked += 1;
            let (vw, vt) = resolve_like_validator(&lexicon, &variant);

            // Only pairs the tokenizer really flattens are evidence. If the tags
            // differ, the transformation was not tag-neutral for this word and
            // the pair proves nothing — count it and move on.
            if bw != vw || bt != vt {
                tag_diffs += 1;
                continue;
            }

            let det = v.validate(&variant);
            let var_ok = matches!(det.result, ValidationResult::Valid);
            if var_ok != base_ok {
                bugs.push(format!(
                    "  base    {:<34} {}\n  variant {:<34} {}   [{label}]\n          issues: {:?}",
                    base,
                    if base_ok { "VALID" } else { "REJECT" },
                    variant,
                    if var_ok { "VALID" } else { "REJECT" },
                    det.grammar_issues
                ));
            }
        }
    }

    println!("=== punctuation-invariance probe ===");
    println!(
        "{checked} variants checked; {tag_diffs} skipped (tags differed, not tag-neutral); \
         {} verdict mismatches\n",
        bugs.len()
    );
    for b in &bugs {
        println!("{b}\n");
    }
    if bugs.is_empty() {
        println!("  no mismatches — verdict is invariant under stripped punctuation.");
    }
}
