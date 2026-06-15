// src/lexicon/thesaurus/adverbs/q.rs - Adverb thesaurus data (Q).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("quickly", adv("at a fast speed; rapidly",
            &["rapidly", "swiftly", "speedily", "fast", "hastily"],
            &["slowly", "gradually", "leisurely"])),
        ("quietly", adv("with little or no sound",
            &["softly", "silently", "noiselessly", "faintly"],
            &["loudly", "noisily"])),
        ("quaintly", adv("in an attractively old-fashioned manner",
            &["charmingly", "picturesquely", "old-fashionedly"],
            &["modishly"])),
        ("queasily", adv("with a feeling of nausea or unease",
            &["nauseatingly", "uneasily", "squeamishly"],
            &["comfortably"])),
        ("querulously", adv("in a complaining, peevish manner",
            &["peevishly", "fretfully", "petulantly", "whiningly"],
            &["contentedly", "cheerfully"])),
        ("questioningly", adv("in an inquiring or doubtful manner",
            &["inquiringly", "quizzically", "doubtfully", "curiously"],
            &["assertively", "knowingly"])),
        ("quizzically", adv("in a puzzled or questioning manner",
            &["questioningly", "inquiringly", "perplexedly", "curiously"],
            &["knowingly", "indifferently"])),
        ("quite", adv("to a fairly or completely high degree",
            &["fairly", "rather", "completely"],
            &[])),
        ("quaveringly", adv("in a tremulous, unsteady voice",
            &["tremulously", "shakily", "falteringly"],
            &["steadily", "firmly"])),
        ("quixotically", adv("in an idealistic and impractical manner",
            &["idealistically", "romantically", "impractically"],
            &["pragmatically", "realistically"])),
        ("quirkily", adv("in an idiosyncratic or peculiar manner",
            &["idiosyncratically", "peculiarly", "eccentrically"],
            &["conventionally", "ordinarily"])),
    ]
}
