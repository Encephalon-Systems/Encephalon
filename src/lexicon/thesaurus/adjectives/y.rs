// src/lexicon/thesaurus/adjectives/y.rs - Adjective thesaurus data (Y).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("yawning", adj("very wide and deep; gaping",
            &["gaping", "cavernous", "vast"],
            &["narrow", "shallow"])),
        ("yearly", adj("happening once a year or every year",
            &["annual", "perennial"],
            &[])),
        ("yearning", adj("feeling an intense longing",
            &["longing", "wistful", "pining"],
            &["indifferent", "content"])),
        ("yeasty", adj("resembling or tasting of yeast",
            &[],
            &[])),
        ("yellow", adj("of the color yellow",
            &["golden", "amber", "lemon"],
            &[])),
        ("yellowish", adj("somewhat yellow; tinged with yellow",
            &[],
            &[])),
        ("yielding", adj("giving way under pressure; submissive",
            &["pliant", "flexible", "compliant"],
            &["rigid", "unyielding"])),
        ("young", adj("having lived for only a short time",
            &["youthful", "juvenile", "immature", "adolescent"],
            &["old", "aged", "elderly"])),
        ("younger", adj("comparative of young; more young",
            &[],
            &[])),
        ("youngest", adj("superlative of young; most young",
            &[],
            &[])),
        ("youthful", adj("young or seeming young; vigorous",
            &["young", "fresh", "sprightly"],
            &["old", "aged"])),
        ("yummy", adj("delicious",
            &["delicious", "tasty", "scrumptious"],
            &[])),
    ]
}
