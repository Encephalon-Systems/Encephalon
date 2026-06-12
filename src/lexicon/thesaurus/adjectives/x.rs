// src/lexicon/thesaurus/adjectives/x.rs - Adjective thesaurus data (X).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("xanthous", adj("yellow or yellowish in color",
            &["yellow", "yellowish", "golden"],
            &[])),
        ("xenophobic", adj("having a deep dislike of foreigners or strangers",
            &["intolerant", "insular", "parochial"],
            &["tolerant", "welcoming"])),
        ("xeric", adj("characterized by or adapted to very dry conditions",
            &["arid", "dry", "parched"],
            &["moist", "humid"])),
    ]
}
