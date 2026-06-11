// src/lexicon/thesaurus/adverbs/b.rs - Adverb thesaurus data (B).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("badly", adv("in an unsatisfactory or unsuccessful way",
            &["poorly", "inadequately", "incompetently"],
            &["well", "nicely"])),
        ("barely", adv("by the smallest margin; only just",
            &["hardly", "scarcely", "only just"],
            &["easily", "amply"])),
        ("bravely", adv("in a way that shows courage",
            &["courageously", "boldly", "fearlessly", "valiantly"],
            &["timidly", "fearfully"])),
        ("briefly", adv("for a short time; in few words",
            &["shortly", "concisely", "momentarily"],
            &["lengthily"])),
    ]
}
