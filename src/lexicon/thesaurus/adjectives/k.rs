// src/lexicon/thesaurus/adjectives/k.rs - Adjective thesaurus data (K).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("kind", adj("having a friendly, generous nature",
            &["caring", "considerate", "compassionate", "gentle", "benevolent"],
            &["cruel", "unkind", "harsh"])),
        ("kinder", adj("comparative of kind; more kind",
            &[],
            &[])),
        ("kinetic", adj("relating to or resulting from motion",
            &[],
            &[])),
        ("keen", adj("eager and enthusiastic; sharp or perceptive",
            &["eager", "enthusiastic", "astute"],
            &["indifferent", "dull"])),
        ("kindly", adj("kind, warm-hearted, and gentle",
            &["benevolent", "genial", "warm"],
            &["unkind", "harsh"])),
        ("kindred", adj("similar in kind; related",
            &["akin", "allied", "like"],
            &["unrelated", "dissimilar"])),
        ("knotty", adj("full of knots; complex and difficult",
            &["complicated", "thorny", "tangled"],
            &["simple", "straightforward"])),
        ("knowledgeable", adj("intelligent and well informed",
            &["informed", "learned", "erudite"],
            &["ignorant", "uninformed"])),
        ("knowing", adj("suggesting secret understanding; shrewd",
            &["shrewd", "astute", "perceptive"],
            &["naive", "oblivious"])),
    ]
}
