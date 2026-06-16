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
        ("xeriscape", verb("landscape using drought-resistant plants to save water",
            &["landscape", "plant", "cultivate"],
            &[])),
        ("xylograph", verb("engrave a design on or print from a wood block",
            &["engrave", "carve", "incise", "etch"],
            &[])),
    ]
}
