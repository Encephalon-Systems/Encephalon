// src/lexicon/thesaurus/adverbs/o.rs - Adverb thesaurus data (O).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("occasionally", adv("at infrequent or irregular intervals",
            &["sometimes", "now and then", "periodically", "intermittently"],
            &["always", "constantly", "never"])),
        ("often", adv("frequently; many times",
            &["frequently", "regularly", "repeatedly", "commonly"],
            &["rarely", "seldom", "infrequently"])),
        ("onward", adv("in a continuing forward direction",
            &["forward", "ahead", "onwards"],
            &["backward"])),
        ("otherwise", adv("in different circumstances; in other respects",
            &["differently", "or else"],
            &[])),
        ("outdoors", adv("in or into the open air",
            &["outside"],
            &["indoors", "inside"])),
        ("outside", adv("in or to the open air; beyond an enclosure",
            &["outdoors", "out", "externally"],
            &["inside", "indoors"])),
        ("outward", adv("toward the outside; away from a center",
            &["outwards", "outside"],
            &["inward"])),
        ("overhead", adv("above one's head; in the sky",
            &["above", "aloft"],
            &["underfoot", "below"])),
        ("overseas", adv("in or to a foreign country across the sea",
            &["abroad"],
            &["home"])),
    ]
}
