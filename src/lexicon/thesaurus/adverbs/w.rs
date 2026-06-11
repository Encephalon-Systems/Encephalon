// src/lexicon/thesaurus/adverbs/w.rs - Adverb thesaurus data (W).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("warmly", adv("in an affectionate or enthusiastic manner",
            &["affectionately", "cordially", "heartily"],
            &["coldly", "coolly"])),
        ("wearily", adv("in a tired manner; with fatigue",
            &["tiredly", "exhaustedly"],
            &["energetically"])),
        ("well", adv("in a good or satisfactory way",
            &["nicely", "skillfully", "admirably", "competently"],
            &["badly", "poorly"])),
    ]
}
