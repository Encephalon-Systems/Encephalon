// src/lexicon/thesaurus/nouns/living_things/animals/mammals/primates/mod.rs - generated taxonomic noun thesaurus node.

use crate::lexicon::thesaurus::{noun, WordSense};

mod apes;
mod monkeys;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = vec![
        ("primate", noun("a mammal of the order including apes, monkeys, and humans",
            &[],
            &[])),
        ("lemur", noun("an arboreal primate of Madagascar with a pointed snout",
            &[],
            &[])),
        ("tarsier", noun("a small nocturnal primate with enormous eyes",
            &[],
            &[])),
    ];
    v.extend(apes::entries());
    v.extend(monkeys::entries());
    v
}
