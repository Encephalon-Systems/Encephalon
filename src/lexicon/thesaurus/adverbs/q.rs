// src/lexicon/thesaurus/adverbs/q.rs - Adverb thesaurus data (Q).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("quickly", adv("at a fast speed; rapidly",
            &["rapidly", "swiftly", "speedily", "fast", "hastily"],
            &["slowly", "gradually", "leisurely"])),
        ("quietly", adv("with little or no sound",
            &["softly", "silently", "noiselessly", "faintly"],
            &["loudly", "noisily"])),
    ]
}
