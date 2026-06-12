// src/lexicon/thesaurus/adverbs/k.rs - Adverb thesaurus data (K).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("keenly", adv("with great eagerness or sharp intensity",
            &["eagerly", "acutely", "intensely", "sharply"],
            &["indifferently", "dully"])),
        ("kindly", adv("in a kind and considerate manner",
            &["benevolently", "considerately", "graciously", "warmly"],
            &["unkindly", "cruelly"])),
        ("knowingly", adv("in a deliberate and aware manner",
            &["deliberately", "consciously", "wittingly", "intentionally"],
            &["unknowingly", "unwittingly"])),
    ]
}
