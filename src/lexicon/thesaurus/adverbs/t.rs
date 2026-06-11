// src/lexicon/thesaurus/adverbs/t.rs - Adverb thesaurus data (T).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("therein", adv("in that place, document, or respect",
            &[],
            &[])),
        ("thereof", adv("of the thing just mentioned",
            &[],
            &[])),
        ("thereon", adv("on or following from the thing just mentioned",
            &[],
            &[])),
        ("thus", adv("as a result or consequence; in this way",
            &["therefore", "hence", "consequently", "so"],
            &[])),
        ("tightly", adv("in a firm or secure manner; closely",
            &["firmly", "securely", "snugly"],
            &["loosely", "slackly"])),
        ("too", adv("to a higher degree than is desirable",
            &["excessively", "overly", "unduly"],
            &[])),
    ]
}
