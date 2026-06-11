// src/lexicon/thesaurus/adverbs/h.rs - Adverb thesaurus data (H).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("happily", adv("in a happy or contented way",
            &["joyfully", "gladly", "cheerfully", "merrily"],
            &["sadly", "unhappily"])),
        ("hardly", adv("scarcely; barely",
            &["barely", "scarcely", "faintly"],
            &["easily", "readily"])),
        ("hastily", adv("with excessive speed or urgency; hurriedly",
            &["hurriedly", "quickly", "rashly"],
            &["slowly", "carefully"])),
        ("henceforth", adv("from this time onward",
            &["henceforward", "from now on"],
            &[])),
        ("herein", adv("in this document or matter",
            &[],
            &[])),
        ("honestly", adv("in a truthful and sincere way",
            &["truthfully", "sincerely", "frankly", "candidly"],
            &["dishonestly", "deceitfully"])),
        ("humbly", adv("in a modest or meek manner",
            &["modestly", "meekly", "submissively"],
            &["proudly", "arrogantly"])),
    ]
}
