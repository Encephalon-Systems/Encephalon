// src/lexicon/thesaurus/adverbs/l.rs - Adverb thesaurus data (L).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("likewise", adv("in the same way; also",
            &["similarly", "also", "too"],
            &[])),
        ("loosely", adv("in a loose or relaxed manner; not tightly",
            &["slackly", "freely", "vaguely"],
            &["tightly", "firmly"])),
        ("loudly", adv("with a lot of volume",
            &["noisily", "boomingly", "deafeningly"],
            &["quietly", "softly", "silently"])),
    ]
}
