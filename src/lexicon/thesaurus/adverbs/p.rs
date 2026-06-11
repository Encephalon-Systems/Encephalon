// src/lexicon/thesaurus/adverbs/p.rs - Adverb thesaurus data (P).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("partly", adv("to some extent; not completely",
            &["partially", "somewhat", "in part", "halfway"],
            &["completely", "entirely", "wholly"])),
        ("patiently", adv("with calm endurance and without complaint",
            &["calmly", "tolerantly", "serenely"],
            &["impatiently", "restlessly"])),
        ("perhaps", adv("used to express uncertainty or possibility",
            &["maybe", "possibly", "conceivably", "perchance"],
            &["certainly", "definitely"])),
        ("politely", adv("in a courteous and respectful manner",
            &["courteously", "respectfully", "graciously"],
            &["rudely", "impolitely"])),
        ("possibly", adv("perhaps; that may be the case",
            &["maybe", "perhaps", "conceivably", "feasibly"],
            &["impossibly", "certainly"])),
        ("probably", adv("almost certainly; as far as one knows",
            &["likely", "presumably", "in all likelihood"],
            &["unlikely", "doubtfully"])),
    ]
}
