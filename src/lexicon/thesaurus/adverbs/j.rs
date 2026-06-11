// src/lexicon/thesaurus/adverbs/j.rs - Adverb thesaurus data (J).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("just", adv("exactly; only a moment ago; simply",
            &["merely", "simply", "barely", "precisely"],
            &[])),
    ]
}
