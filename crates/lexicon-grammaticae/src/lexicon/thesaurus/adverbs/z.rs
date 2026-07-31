// src/lexicon/thesaurus/adverbs/z.rs - Adverb thesaurus data (Z).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("zealously", adv("with great enthusiasm and fervor",
            &["fervently", "ardently", "passionately", "eagerly"],
            &["apathetically", "indifferently"])),
        ("zestfully", adv("with hearty enjoyment and energy",
            &["enthusiastically", "energetically", "heartily", "eagerly"],
            &["listlessly", "apathetically"])),
        ("zanily", adv("in an amusingly unconventional manner",
            &["wackily", "madcap", "comically"],
            &["soberly", "conventionally"])),
        ("zippily", adv("in a bright, brisk, and lively manner",
            &["briskly", "snappily", "energetically"],
            &["sluggishly", "languidly"])),
    ]
}
