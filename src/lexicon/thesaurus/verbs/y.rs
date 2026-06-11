// src/lexicon/thesaurus/verbs/y.rs - Verb thesaurus entries: Y.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("yank", verb("pull something with a jerk",
            &["jerk", "tug", "wrench", "pull"],
            &[])),
        ("yearn", verb("have an intense longing for",
            &["long", "pine", "crave", "hanker"],
            &[])),
        ("yield", verb("produce or provide; give way",
            &["produce", "generate", "surrender", "relent"],
            &["resist", "withhold"])),
        ("yelp", verb("give a sharp, shrill cry",
            &["yip", "yap", "squeal", "cry out"],
            &[])),
    ]
}
