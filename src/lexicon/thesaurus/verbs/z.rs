// src/lexicon/thesaurus/verbs/z.rs - Verb thesaurus entries: Z.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("zigzag", verb("move with sharp alternating turns",
            &["weave", "crisscross", "wind", "meander"],
            &[])),
    ]
}
