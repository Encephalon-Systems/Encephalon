// src/lexicon/thesaurus/adverbs/y.rs - Adverb thesaurus data (Y).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("yearly", adv("once a year; every year",
            &["annually", "perennially"],
            &[])),
        ("yearningly", adv("with wistful longing",
            &["longingly", "wistfully", "achingly", "hungrily"],
            &["indifferently"])),
        ("yesterday", adv("on the day before today",
            &["recently"],
            &["tomorrow", "today"])),
        ("yet", adv("up until now; even so",
            &["still", "nonetheless", "hitherto"],
            &[])),
        ("yieldingly", adv("in a compliant or submissive manner",
            &["compliantly", "pliantly", "submissively"],
            &["rigidly", "obstinately"])),
        ("youthfully", adv("in a young, fresh, or vigorous manner",
            &["freshly", "vigorously", "sprightly"],
            &["agedly", "wearily"])),
    ]
}
