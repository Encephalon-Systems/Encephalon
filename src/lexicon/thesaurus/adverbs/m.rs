// src/lexicon/thesaurus/adverbs/m.rs - Adverb thesaurus data (M).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("maybe", adv("perhaps; possibly",
            &["perhaps", "possibly", "conceivably"],
            &["definitely", "certainly"])),
        ("meanwhile", adv("in the intervening period of time",
            &["meantime", "in the interim"],
            &[])),
        ("mostly", adv("for the greater part; mainly",
            &["mainly", "chiefly", "largely", "predominantly"],
            &["rarely", "barely"])),
    ]
}
