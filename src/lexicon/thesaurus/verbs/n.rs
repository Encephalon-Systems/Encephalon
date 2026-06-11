// src/lexicon/thesaurus/verbs/n.rs - Verb thesaurus entries: N.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("nibble", verb("take small bites of food",
            &["gnaw", "nip", "peck"],
            &["gulp", "devour"])),
        ("nod", verb("lower and raise the head briefly in agreement or greeting",
            &["bow"],
            &[])),
        ("narrate", verb("give a spoken or written account of",
            &["recount", "relate", "tell", "chronicle"],
            &[])),
        ("navigate", verb("plan and direct a course",
            &["steer", "pilot", "guide", "maneuver"],
            &[])),
        ("negotiate", verb("reach an agreement through discussion",
            &["bargain", "mediate", "broker", "haggle"],
            &[])),
        ("nourish", verb("provide with food and sustenance",
            &["feed", "sustain", "nurture", "foster"],
            &["starve", "deprive"])),
        ("nurture", verb("care for and encourage growth",
            &["foster", "cultivate", "nourish", "raise"],
            &["neglect"])),
        ("nestle", verb("settle snugly and comfortably",
            &["snuggle", "nuzzle", "cuddle", "huddle"],
            &[])),
        ("notify", verb("inform formally of something",
            &["inform", "tell", "advise", "alert"],
            &[])),
        ("nudge", verb("prod gently, especially with the elbow",
            &["prod", "poke", "elbow", "push"],
            &[])),
        ("nullify", verb("make legally void; cancel out",
            &["invalidate", "cancel", "negate", "void"],
            &["validate", "confirm"])),
    ]
}
