// src/lexicon/thesaurus/adverbs/i.rs - Adverb thesaurus data (I).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("immediately", adv("at once; without delay",
            &["instantly", "promptly", "right away", "straightaway"],
            &["later", "eventually"])),
        ("indoors", adv("into or within a building",
            &["inside"],
            &["outdoors", "outside"])),
        ("inside", adv("within an enclosed space; indoors",
            &["indoors", "within", "internally"],
            &["outside", "outdoors"])),
        ("inward", adv("toward the inside; into the mind or spirit",
            &["inwards", "inside"],
            &["outward"])),
    ]
}
