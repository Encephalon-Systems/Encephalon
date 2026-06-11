// src/lexicon/thesaurus/adverbs/u.rs - Adverb thesaurus data (U).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("upstairs", adv("up the stairs; on an upper floor",
            &[],
            &["downstairs"])),
        ("upward", adv("toward a higher place or level",
            &["upwards", "up", "aloft"],
            &["downward"])),
        ("usually", adv("under normal conditions; generally",
            &["normally", "generally", "typically", "ordinarily"],
            &["rarely", "seldom"])),
    ]
}
