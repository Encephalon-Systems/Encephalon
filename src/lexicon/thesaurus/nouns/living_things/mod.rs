// src/lexicon/thesaurus/nouns/living_things/mod.rs - generated taxonomic noun thesaurus node.

use crate::lexicon::thesaurus::WordSense;

mod animals;
mod plants;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v: Vec<(&'static str, WordSense)> = Vec::new();
    v.extend(animals::entries());
    v.extend(plants::entries());
    v
}
