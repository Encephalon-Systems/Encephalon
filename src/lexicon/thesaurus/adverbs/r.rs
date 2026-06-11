// src/lexicon/thesaurus/adverbs/r.rs - Adverb thesaurus data (R).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("rapidly", adv("with great speed; quickly",
            &["quickly", "swiftly", "speedily"],
            &["slowly", "gradually"])),
        ("rarely", adv("not often; seldom",
            &["seldom", "infrequently", "occasionally"],
            &["often", "frequently", "always"])),
        ("really", adv("in actual fact; very",
            &["truly", "genuinely", "actually", "honestly"],
            &[])),
        ("recently", adv("at a recent time; not long ago",
            &["lately", "newly", "freshly", "of late"],
            &["long ago", "formerly"])),
        ("roughly", adv("in a coarse or harsh manner; approximately",
            &["harshly", "coarsely", "approximately"],
            &["gently", "precisely"])),
    ]
}
