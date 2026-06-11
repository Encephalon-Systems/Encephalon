// src/lexicon/thesaurus/verbs/k.rs - Verb thesaurus entries: K.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("know", verb("be aware of through observation or information",
            &["understand", "recognize", "comprehend", "realize"],
            &[])),
        ("keep", verb("continue to have; retain possession of",
            &["retain", "hold", "preserve", "maintain", "save"],
            &["lose", "discard", "release"])),
        ("kindle", verb("set alight; arouse a feeling",
            &["ignite", "light", "spark", "rouse"],
            &["extinguish"])),
        ("knit", verb("make fabric by interlocking loops of yarn; unite",
            &["weave", "interlock", "bind", "unite"],
            &[])),
        ("knead", verb("work dough or muscle by pressing",
            &["work", "massage", "pummel", "press"],
            &[])),
        ("knot", verb("tie in a knot; tangle",
            &["tie", "bind", "tangle", "entangle"],
            &["untie"])),
        ("kneel", verb("rest on one's knees",
            &["genuflect", "stoop"],
            &["stand", "rise"])),
    ]
}
