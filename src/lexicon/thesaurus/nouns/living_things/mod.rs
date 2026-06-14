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

/// Animals and plants carry distinct semantic fields, so split them here rather
/// than at the parent (which only sees the merged `entries()`).
pub(super) fn categorized_nouns() -> Vec<(&'static str, super::NounCategory)> {
    use super::NounCategory::{Animal, Plant};
    let mut v: Vec<(&'static str, super::NounCategory)> =
        animals::entries().into_iter().map(|(w, _)| (w, Animal)).collect();
    v.extend(plants::entries().into_iter().map(|(w, _)| (w, Plant)));
    v
}
