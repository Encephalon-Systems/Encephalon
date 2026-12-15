// src/lexicon/thesaurus/bulk.rs - Thesaurus mirror for the bulk vocabulary.
//
// One machine-generated sense per headword in `crate::lexicon::bulk_vocab::WORDS`,
// keyed to the same `classify` part of speech the lexicon registration uses, so
// the dictionary and tagger never disagree. The glosses are generic placeholders
// — these words were imported in bulk and have no authored definitions.

use super::{adj, adv, noun, verb, WordSense};
use crate::lexicon::bulk_vocab::{self, BulkPos};

fn noun_gloss(word: &str) -> String {
    let article = match word.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    };
    format!("a thing or concept: {article} {word}")
}

fn verb_gloss(word: &str) -> String {
    format!("to {word}; to perform the action of {word}")
}

fn adj_gloss(word: &str) -> String {
    format!("having the quality of being {word}")
}

fn adv_gloss(word: &str) -> String {
    format!("in a manner that is {word}")
}

/// Is `gloss` the generated placeholder for `word` — an entry that names the
/// word and says nothing about it? Compared against the generators
/// themselves, every part of speech, so the test cannot drift from them.
pub(super) fn is_placeholder(word: &str, gloss: &str) -> bool {
    let g = gloss.trim_end_matches('.');
    [noun_gloss(word), verb_gloss(word), adj_gloss(word), adv_gloss(word)].iter().any(|p| p == g)
}

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    bulk_vocab::WORDS
        .iter()
        .map(|&w| {
            let sense = match bulk_vocab::classify(w) {
                BulkPos::Noun => noun(&noun_gloss(w), &[], &[]),
                BulkPos::Verb => verb(&verb_gloss(w), &[], &[]),
                BulkPos::Adjective => adj(&adj_gloss(w), &[], &[]),
                BulkPos::Adverb => adv(&adv_gloss(w), &[], &[]),
            };
            (w, sense)
        })
        .collect()
}
