// src/lexicon/thesaurus/nouns/bulk.rs - Thesaurus mirror for the bulk vocabulary.
//
// One generic noun sense per headword in `crate::lexicon::bulk_vocab::WORDS`,
// built at load time so the dictionary/tagger boundary stays consistent (every
// bulk lexicon noun resolves to a thesaurus entry). The glosses are
// machine-generated placeholders — these words were imported in bulk and have
// no authored definitions.

use crate::lexicon::thesaurus::{noun, WordSense};

/// Generate a generic placeholder gloss for a bulk-imported headword.
fn gloss(word: &str) -> String {
    let article = match word.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    };
    format!("a thing or concept: {article} {word}")
}

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    crate::lexicon::bulk_vocab::WORDS
        .iter()
        .map(|&w| (w, noun(&gloss(w), &[], &[])))
        .collect()
}
