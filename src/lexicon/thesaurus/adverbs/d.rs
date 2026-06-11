// src/lexicon/thesaurus/adverbs/d.rs - Adverb thesaurus data (D).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("deeply", adv("to a great depth or degree; profoundly",
            &["profoundly", "intensely", "greatly"],
            &["shallowly", "slightly"])),
        ("downstairs", adv("down the stairs; on a lower floor",
            &[],
            &["upstairs"])),
    ]
}
