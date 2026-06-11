// src/lexicon/thesaurus/adverbs/g.rs - Adverb thesaurus data (G).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("gently", adv("in a soft, mild, or careful manner",
            &["softly", "tenderly", "mildly", "lightly"],
            &["roughly", "harshly", "forcefully"])),
        ("gracefully", adv("in an elegant and pleasing manner",
            &["elegantly", "smoothly", "fluidly"],
            &["clumsily", "awkwardly"])),
    ]
}
