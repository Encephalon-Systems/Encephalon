// src/lexicon/thesaurus/verbs/x.rs - Verb thesaurus entries: X.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("xerox", verb("copy a document on a photocopier",
            &["photocopy", "copy", "duplicate", "reproduce"],
            &[])),
        ("xray", verb("examine or photograph with x-rays",
            &["scan", "examine", "radiograph"],
            &[])),
        ("xerocopy", verb("reproduce by xerographic copying",
            &["photocopy", "copy", "duplicate"],
            &[])),
    ]
}
