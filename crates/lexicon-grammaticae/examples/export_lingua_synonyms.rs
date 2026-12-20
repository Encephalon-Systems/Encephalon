//! Export thesaurus synonym pairs for Lingua's training.
//!
//! Reads Lingua's vocabulary (one word per line) from the path given as the
//! first argument and prints `word<TAB>synonym<TAB>part of speech` for every
//! pair where both words are in the vocabulary, the synonym is listed under a
//! sense with a known part of speech, and the synonym itself has a sense with
//! that same part of speech and a real (non-placeholder) definition. Pairs are
//! printed in both directions only when the thesaurus lists them both ways.
//!
//! cargo run --release -p lexicon_grammaticae --no-default-features \
//!     --example export_lingua_synonyms -- vocab.txt > synonyms.tsv

use std::collections::BTreeSet;

use lexicon_grammaticae::lexicon::{thesaurus, WordType};

fn defined_as(word: &str, pos: &WordType) -> bool {
    thesaurus::define(word)
        .iter()
        .any(|(t, gloss)| t == pos && !thesaurus::is_placeholder_gloss(word, gloss))
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: export_lingua_synonyms VOCAB");
    let text = std::fs::read_to_string(&path).expect("read vocabulary");
    let vocab: BTreeSet<&str> = text.lines().map(str::trim).filter(|w| !w.is_empty()).collect();
    let mut pairs = BTreeSet::new();
    for &word in &vocab {
        if !word.chars().all(|c| c.is_ascii_lowercase()) {
            continue;
        }
        let Some(entry) = thesaurus::lookup(word) else { continue };
        for sense in &entry.senses {
            if sense.part_of_speech == WordType::Unknown || !defined_as(word, &sense.part_of_speech) {
                continue;
            }
            for synonym in &sense.synonyms {
                let synonym = synonym.to_lowercase();
                if synonym != word
                    && vocab.contains(synonym.as_str())
                    && defined_as(&synonym, &sense.part_of_speech)
                {
                    pairs.insert((word.to_string(), synonym, format!("{:?}", sense.part_of_speech)));
                }
            }
        }
    }
    for (word, synonym, pos) in pairs {
        println!("{word}\t{synonym}\t{pos}");
    }
}
