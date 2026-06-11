// src/lexicon/thesaurus/adverbs/v.rs - Adverb thesaurus data (V).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("vaguely", adv("in an unclear or imprecise manner",
            &["unclearly", "indistinctly", "roughly"],
            &["clearly", "precisely"])),
        ("very", adv("in a high degree",
            &["extremely", "highly", "exceedingly", "really", "greatly"],
            &["slightly", "barely"])),
    ]
}
