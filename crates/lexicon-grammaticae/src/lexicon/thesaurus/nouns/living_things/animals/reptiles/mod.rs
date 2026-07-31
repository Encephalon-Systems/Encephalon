// src/lexicon/thesaurus/nouns/living_things/animals/reptiles/mod.rs - generated taxonomic noun thesaurus node.

use crate::lexicon::thesaurus::{noun, WordSense};

mod lizards;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = vec![
        ("tortoise", noun("a slow-moving land reptile with a domed shell",
            &[],
            &[])),
        ("terrapin", noun("a small freshwater turtle",
            &[],
            &[])),
        ("python", noun("a large nonvenomous snake that kills by constriction",
            &[],
            &[])),
        ("cobra", noun("a venomous snake that spreads a hood when threatened",
            &[],
            &[])),
        ("viper", noun("a venomous snake with long hinged fangs",
            &[],
            &[])),
        ("rattlesnake", noun("a venomous American snake with a rattling tail",
            &[],
            &[])),
        ("boa", noun("a large nonvenomous snake that crushes its prey",
            &[],
            &[])),
        ("anaconda", noun("a very large semiaquatic constricting snake",
            &[],
            &[])),
        ("caiman", noun("a small alligator-like reptile of Central and South America",
            &[],
            &[])),
    ];
    v.extend(lizards::entries());
    v
}
