// Probe: how are physical-property adjectives ACTUALLY used in the corpus?
//
// The candidate new sense dimension is "a physical-property adjective needs a
// noun that can hold that property" — "empty tunas", "the story is soft", "a
// fresh scoundrel". The danger is metaphor: "a hard question", "a sharp mind",
// "fresh troops", "a rotten deal" are all normal English, and a tier that fires
// on them is worse than no tier at all.
//
// Abstract nouns are already gated out by the checker's concreteness test, so
// what matters is how often each adjective lands on a CONCRETE noun of the
// "wrong" field in real prose. This sweep counts exactly that, per adjective,
// with the head nouns it found — so each tier can be authored against evidence
// instead of intuition.

#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)]
mod markdown;

use std::collections::BTreeMap;
use std::path::Path;

use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField};
use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words};

/// Candidate tiers: (adjective, tier label).
const CANDIDATES: &[(&str, &str)] = &[
    ("empty", "hollow"), ("hollow", "hollow"), ("full", "hollow"),
    ("soft", "texture"), ("hard", "texture"), ("smooth", "texture"),
    ("rough", "texture"), ("sharp", "texture"), ("blunt", "texture"),
    ("fresh", "spoilage"), ("stale", "spoilage"), ("rotten", "spoilage"),
    ("ripe", "spoilage"), ("moldy", "spoilage"),
    ("heavy", "weight"), ("light", "weight"),
    ("clean", "cleanliness"), ("dirty", "cleanliness"),
    ("wet", "moisture"), ("dry", "moisture"),
];

fn resolve_like_validator(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let words = expand_contractions(split_words(&sentence.to_lowercase()));
    let _caps = CapsHintGuard::install(caps_mask(sentence));
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".into());

    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);

    let mut files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));

    // adjective -> head noun -> (count, field)
    let mut uses: BTreeMap<&str, BTreeMap<String, (usize, SemanticField)>> = BTreeMap::new();

    for (_p, doc) in &files {
        for s in &doc.sentences {
            let (words, tags) = resolve_like_validator(&lex, s);
            for i in 0..words.len() {
                if !matches!(tags[i], WordType::Adjective) {
                    continue;
                }
                let Some(&(adj, _)) = CANDIDATES.iter().find(|(a, _)| *a == words[i]) else {
                    continue;
                };
                // Attributive: scan forward past stacked adjectives to the head.
                let mut j = i + 1;
                while j < words.len() && matches!(tags[j], WordType::Adjective) {
                    j += 1;
                }
                if j >= words.len() || !matches!(tags[j], WordType::NounSg | WordType::NounPl) {
                    continue;
                }
                let head = words[j].clone();
                let field = get_semantic_field(&head);
                let e = uses
                    .entry(adj)
                    .or_default()
                    .entry(head)
                    .or_insert((0, field));
                e.0 += 1;
            }
        }
    }

    println!("=== corpus uses of candidate physical-property adjectives ===");
    println!("(field Unknown/abstract is already gated out by the concreteness test)\n");
    for (adj, tier) in CANDIDATES {
        let Some(heads) = uses.get(adj) else {
            println!("-- {adj} [{tier}]: (no corpus uses)");
            continue;
        };
        let total: usize = heads.values().map(|(n, _)| n).sum();
        println!("-- {adj} [{tier}]: {total} uses across {} heads", heads.len());
        let mut v: Vec<_> = heads.iter().collect();
        v.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
        for chunk in v.chunks(4) {
            let line: Vec<String> = chunk
                .iter()
                .map(|(h, (n, f))| format!("{h}({n},{f:?})"))
                .collect();
            println!("     {}", line.join("  "));
        }
    }
}
