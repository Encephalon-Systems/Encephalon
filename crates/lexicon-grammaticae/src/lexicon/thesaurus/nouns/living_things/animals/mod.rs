// src/lexicon/thesaurus/nouns/living_things/animals/mod.rs - generated taxonomic noun thesaurus node.

use crate::lexicon::thesaurus::{noun, WordSense};

mod birds;
mod mammals;
mod reptiles;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = vec![
        ("mammal", noun("a warm-blooded vertebrate that nourishes young with milk",
            &[],
            &[])),
        ("reptile", noun("a cold-blooded scaly vertebrate such as a snake or lizard",
            &[],
            &[])),
        ("amphibian", noun("a cold-blooded vertebrate living both in water and on land",
            &[],
            &[])),
        ("rodent", noun("a gnawing mammal with strong constantly growing incisors",
            &[],
            &[])),
        // Was only in verbs/sublexicon.rs, so it tagged VerbBase and "The
        // children are vermin." had no predicate nominal for the ethics
        // checker to see.
        ("vermin", noun("small animals or insects regarded as pests",
            &["pest"],
            &[])),
        ("marsupial", noun("a mammal whose young develop in a pouch",
            &[],
            &[])),
        ("carnivore", noun("an animal that feeds on flesh",
            &["predator"],
            &["herbivore"])),
        ("herbivore", noun("an animal that feeds on plants",
            &[],
            &["carnivore"])),
        // Keep this entry, not the former history.rs duplicate: animals::entries()
        // is what living_things::categorized_nouns() maps to NounCategory::Animal,
        // so this file — not the richer-looking one — is what classifies creature
        // as animate for the sense checker. Synonyms merged in from that copy.
        ("creature", noun("a living being, especially an animal",
            &["beast", "animal", "being", "organism"],
            &[])),
    ];
    v.extend(birds::entries());
    v.extend(mammals::entries());
    v.extend(reptiles::entries());
    v
}
