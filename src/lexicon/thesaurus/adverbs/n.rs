// src/lexicon/thesaurus/adverbs/n.rs - Adverb thesaurus data (N).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("nearby", adv("not far away; close at hand",
            &["close", "near", "adjacent", "at hand"],
            &["far", "distant"])),
        ("nervously", adv("in a tense or anxious manner",
            &["anxiously", "uneasily", "tensely"],
            &["calmly", "confidently"])),
        ("never", adv("not on any occasion; at no time",
            &["not ever"],
            &["always", "constantly", "frequently"])),
        ("nevertheless", adv("in spite of that; even so",
            &["nonetheless", "however", "still"],
            &[])),
        ("nonetheless", adv("in spite of that; nevertheless",
            &["nevertheless", "however", "still"],
            &[])),
        ("now", adv("at the present time or moment",
            &["currently", "presently", "immediately", "instantly"],
            &["later", "then", "afterward"])),
        ("nowhere", adv("in or to no place",
            &["no place"],
            &["everywhere", "somewhere"])),
    ]
}
