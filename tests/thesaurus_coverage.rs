// tests/thesaurus_coverage.rs - Ensure the thesaurus reflects the lexicon.
//
// The engine's word lists (src/lexicon/<pos>/) and the authored thesaurus
// (src/lexicon/thesaurus/<pos>/) are separate datasets that drift apart as words
// are added to one but not the other. This test makes "the thesaurus reflects
// the lexicon" measurable and — for adjectives — enforced: every adjective the
// engine knows must have a thesaurus entry, except a small allowlist of tokens
// that live in the adjective word-lists but are not dictionary adjectives
// (determiners, quantifiers, intensifier adverbs, a few nouns).
//
// Adverbs are likewise enforced (every lexicon adverb needs a thesaurus entry,
// minus the ADV_NON_DICTIONARY allowlist of conjunctions / prepositions /
// interjections / mis-filed adjectives). Noun coverage is reported (run with
// `--nocapture`) but not yet hard-enforced — that backlog is larger and closed
// incrementally.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Every `.rs` file directly inside `rel` (one level; not recursive).
fn files_in(rel: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(root().join(rel))
        .unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |x| x == "rs"))
        .collect();
    v.sort();
    v
}

/// All double-quoted, all-lowercase (`[a-z]` + `-`) tokens of length >= 2 in a
/// file — i.e. the word-list entries in a lexicon sublexicon file.
fn quoted_words(path: &Path, out: &mut BTreeSet<String>) {
    let src = fs::read_to_string(path).unwrap();
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            let tok = &src[start..j];
            if tok.len() >= 2 && tok.bytes().all(|c| c.is_ascii_lowercase() || c == b'-') {
                out.insert(tok.to_string());
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
}

/// Every `.rs` file under `dir`, recursively. The noun thesaurus organizes some
/// vocabulary in subtrees (living_things/, inanimate/) whose entries would be
/// invisible to a single-level scan, so the coverage measurement must recurse.
fn rs_files_recursive(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                out.extend(rs_files_recursive(&p));
            } else if p.extension().map_or(false, |x| x == "rs") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// All thesaurus entry keys (`("word",` at the start of an entry line) under a
/// thesaurus POS directory, scanned recursively. Dispatch `mod.rs` files contain
/// no entry lines (their `("` never starts a trimmed line), so they contribute
/// nothing and need not be excluded.
fn thesaurus_keys(rel: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for path in rs_files_recursive(&root().join(rel)) {
        for line in fs::read_to_string(&path).unwrap().lines() {
            let t = line.trim_start();
            if let Some(rest) = t.strip_prefix("(\"") {
                if let Some(end) = rest.find('"') {
                    let key = &rest[..end];
                    if !key.is_empty() {
                        keys.insert(key.to_string());
                    }
                }
            }
        }
    }
    keys
}

/// Union of all quoted words across the lexicon sublexicon files under `rel`.
fn lexicon_words(rel: &str) -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    for path in files_in(rel) {
        if path.file_name().and_then(|n| n.to_str()) == Some("mod.rs") {
            continue;
        }
        quoted_words(&path, &mut words);
    }
    words
}

/// Tokens that live in the adjective word-lists but are not dictionary
/// adjectives, so they are exempt from thesaurus coverage: determiners /
/// quantifiers, intensifier adverbs, and a few nouns.
const ADJ_NON_DICTIONARY: &[&str] = &[
    // intensifier / degree adverbs
    "absolutely", "completely", "extremely", "incredibly", "moderately", "quite",
    "rather", "slightly", "somewhat", "totally", "unbelievably", "utterly", "very",
    // determiners / quantifiers
    "all", "any", "both", "each", "either", "enough", "every", "neither", "no",
    "none", "own", "some",
    // nouns that ended up in adjective lists
    "quarter", "runner", "sale",
];

#[test]
fn thesaurus_reflects_every_lexicon_adjective() {
    let lex = lexicon_words("src/lexicon/adjectives");
    let thes = thesaurus_keys("src/lexicon/thesaurus/adjectives");
    let allow: BTreeSet<String> = ADJ_NON_DICTIONARY.iter().map(|s| s.to_string()).collect();

    let missing: Vec<String> = lex
        .difference(&thes)
        .filter(|w| !allow.contains(*w))
        .cloned()
        .collect();

    assert!(
        missing.is_empty(),
        "{} lexicon adjective(s) have no thesaurus entry (add them under \
         src/lexicon/thesaurus/adjectives/, or, if not a real adjective, to \
         ADJ_NON_DICTIONARY): {:?}",
        missing.len(),
        missing
    );

    // Guard the allowlist against rot: every exemption must still be a lexicon
    // adjective that genuinely lacks a thesaurus entry.
    let stale: Vec<&str> = ADJ_NON_DICTIONARY
        .iter()
        .filter(|w| !lex.contains(**w) || thes.contains(**w))
        .copied()
        .collect();
    assert!(
        stale.is_empty(),
        "stale ADJ_NON_DICTIONARY exemptions (no longer needed): {stale:?}"
    );
}

/// Tokens that live in the adverb word-lists but are not dictionary adverbs, so
/// they are exempt from thesaurus coverage: conjunctions, prepositions,
/// interjections, determiners/pronouns, and adjectives that ended up in the
/// adverb lists.
const ADV_NON_DICTIONARY: &[&str] = &[
    // conjunctions
    "albeit", "although", "and", "as", "nor", "though", "whereas", "whilst",
    // prepositions
    "circa", "confronting",
    "facing", "following", "preceding", "surrounding",
    // interjections / response particles
    "nah", "nay", "nope", "yes",
    // determiners / pronouns / particles
    "no", "none", "nothing", "such", "plenty", "plus",
    // adjectives (and nouns) that ended up in adverb lists
    "adjacent", "bottommost", "cowardly", "distant", "faraway", "lowermost",
    "negative", "neighboring", "paramount", "port", "preeminent", "salty",
    "starboard", "supreme", "timely", "topmost", "ultimate", "unequaled",
    "unmatched", "unrivaled", "uppermost", "utmost",
];

#[test]
fn thesaurus_reflects_every_lexicon_adverb() {
    let lex = lexicon_words("src/lexicon/adverbs");
    let thes = thesaurus_keys("src/lexicon/thesaurus/adverbs");
    let allow: BTreeSet<String> = ADV_NON_DICTIONARY.iter().map(|s| s.to_string()).collect();

    let missing: Vec<String> = lex
        .difference(&thes)
        .filter(|w| !allow.contains(*w))
        .cloned()
        .collect();

    assert!(
        missing.is_empty(),
        "{} lexicon adverb(s) have no thesaurus entry (add them under \
         src/lexicon/thesaurus/adverbs/, or, if not a real adverb, to \
         ADV_NON_DICTIONARY): {:?}",
        missing.len(),
        missing
    );

    // Guard the allowlist against rot: every exemption must still be a lexicon
    // adverb that genuinely lacks a thesaurus entry.
    let stale: Vec<&str> = ADV_NON_DICTIONARY
        .iter()
        .filter(|w| !lex.contains(**w) || thes.contains(**w))
        .copied()
        .collect();
    assert!(
        stale.is_empty(),
        "stale ADV_NON_DICTIONARY exemptions (no longer needed): {stale:?}"
    );
}

/// Tokens that live in the noun word-lists but are not dictionary nouns, so they
/// are exempt from thesaurus coverage: quantifiers, pronouns, temporal adverbs,
/// and a few adjectives that ended up in the noun lists.
const NOUN_NON_DICTIONARY: &[&str] = &[
    // quantifiers / determiners
    "all", "any", "each", "every", "few", "most", "none", "some",
    // indefinite pronouns
    "anybody", "anyone", "anything", "everybody", "everyone", "everything",
    "nobody", "nothing", "somebody", "someone", "something",
    // temporal / other adverbs
    "later", "now", "then",
    // adjectives that ended up in noun lists
    "frozen", "social",
];

#[test]
fn thesaurus_reflects_every_lexicon_noun() {
    let lex = lexicon_words("src/lexicon/nouns/sublexicon");
    let thes = thesaurus_keys("src/lexicon/thesaurus/nouns");
    let allow: BTreeSet<String> = NOUN_NON_DICTIONARY.iter().map(|s| s.to_string()).collect();

    let missing: Vec<String> = lex
        .difference(&thes)
        .filter(|w| !allow.contains(*w))
        .cloned()
        .collect();

    assert!(
        missing.is_empty(),
        "{} lexicon noun(s) have no thesaurus entry (add them under \
         src/lexicon/thesaurus/nouns/, or, if not a real noun, to \
         NOUN_NON_DICTIONARY): {:?}",
        missing.len(),
        missing
    );

    // Guard the allowlist against rot: every exemption must still be a lexicon
    // noun that genuinely lacks a thesaurus entry.
    let stale: Vec<&str> = NOUN_NON_DICTIONARY
        .iter()
        .filter(|w| !lex.contains(**w) || thes.contains(**w))
        .copied()
        .collect();
    assert!(
        stale.is_empty(),
        "stale NOUN_NON_DICTIONARY exemptions (no longer needed): {stale:?}"
    );
}

#[test]
fn report_thesaurus_coverage() {
    for (pos, lex_dir, thes_dir) in [
        ("adjectives", "src/lexicon/adjectives", "src/lexicon/thesaurus/adjectives"),
        ("adverbs", "src/lexicon/adverbs", "src/lexicon/thesaurus/adverbs"),
        ("nouns", "src/lexicon/nouns/sublexicon", "src/lexicon/thesaurus/nouns"),
    ] {
        let lex = lexicon_words(lex_dir);
        let thes = thesaurus_keys(thes_dir);
        let covered = lex.iter().filter(|w| thes.contains(*w)).count();
        let gap = lex.len() - covered;
        let pct = if lex.is_empty() { 100.0 } else { covered as f64 * 100.0 / lex.len() as f64 };
        println!(
            "coverage: {pos:<10} {covered}/{} lexicon words reflected ({pct:.1}%), {gap} missing",
            lex.len()
        );
    }
}

/// A duplicate thesaurus key does NOT shadow — `THESAURUS` maps each word to a
/// `Vec<WordSense>` and pushes, so a word defined in two files ends up with two
/// near-identical senses and `lookup` reports both. That is invisible at a
/// glance and was only ever caught by remembering to run a grep by hand, so it
/// accumulated (cancer/diabetes/pneumonia were duplicated between health.rs and
/// diseases.rs; creature between history.rs and living_things/animals).
///
/// Note when fixing one: the copy to KEEP is not always the richer-looking one.
/// `living_things::categorized_nouns()` classifies whatever is in
/// `animals::entries()` as an Animal, so deleting that copy of "creature" would
/// silently drop it to SemanticField::Unknown and change the sense checker's
/// animacy verdict.
#[test]
fn no_duplicate_thesaurus_keys() {
    for area in ["nouns", "verbs", "adjectives", "adverbs"] {
        let dir = root().join("src/lexicon/thesaurus").join(area);
        if !dir.exists() {
            continue;
        }
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut dups: BTreeSet<String> = BTreeSet::new();
        for path in rs_files_recursive(&dir) {
            for line in fs::read_to_string(&path).unwrap().lines() {
                // Entry lines are indented exactly 8 spaces; a one-word gloss
                // like ("yummy", adj("delicious", … must not read as a key.
                let Some(rest) = line.strip_prefix("        (\"") else { continue };
                let Some(end) = rest.find('"') else { continue };
                let key = &rest[..end];
                if key.is_empty() || !rest[end..].starts_with("\", ") {
                    continue;
                }
                if !seen.insert(key.to_string()) {
                    dups.insert(key.to_string());
                }
            }
        }
        assert!(
            dups.is_empty(),
            "duplicate {area} thesaurus keys (each yields a second redundant sense \
             from lookup): {dups:?}"
        );
    }
}
