// src/lexicon/thesaurus/adverbs/a.rs - Adverb thesaurus data (A).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("abroad", adv("in or to a foreign country",
            &["overseas", "away"],
            &["home"])),
        ("absolutely", adv("with no qualification; completely",
            &["completely", "totally", "utterly", "entirely"],
            &["partially", "somewhat"])),
        ("almost", adv("not quite; very nearly",
            &["nearly", "practically", "virtually", "approximately"],
            &[])),
        ("always", adv("on every occasion; at all times",
            &["constantly", "continually", "perpetually", "invariably"],
            &["never", "rarely", "seldom"])),
        ("angrily", adv("in a manner showing anger",
            &["furiously", "irritably", "crossly", "indignantly"],
            &["calmly", "gently"])),
        ("anywhere", adv("in or to any place",
            &["anyplace"],
            &["nowhere"])),
        ("apart", adv("separated by a distance; into pieces",
            &["separately", "aside", "asunder"],
            &["together"])),
        ("aside", adv("to one side; out of the way",
            &["apart", "away", "sideways"],
            &[])),
    ]
}
