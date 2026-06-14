// src/lexicon/thesaurus/nouns/inanimate/mod.rs - generated taxonomic noun thesaurus node.

use crate::lexicon::thesaurus::WordSense;

mod chemistry;
mod geology;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v: Vec<(&'static str, WordSense)> = Vec::new();
    v.extend(chemistry::entries());
    v.extend(geology::entries());
    v
}
