// src/lexicon/thesaurus/adverbs/s.rs - Adverb thesaurus data (S).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("sadly", adv("in a sorrowful manner; unfortunately",
            &["sorrowfully", "unhappily", "mournfully", "regrettably"],
            &["happily", "gladly"])),
        ("seldom", adv("not often; rarely",
            &["rarely", "infrequently", "hardly ever"],
            &["often", "frequently"])),
        ("sharply", adv("in a sudden, severe, or distinct manner",
            &["abruptly", "severely", "distinctly"],
            &["gently", "gradually"])),
        ("sideways", adv("toward or from one side",
            &["laterally", "edgewise"],
            &[])),
        ("sincerely", adv("in a genuine and heartfelt manner",
            &["genuinely", "honestly", "earnestly"],
            &["insincerely", "falsely"])),
        ("slowly", adv("at a slow speed",
            &["gradually", "leisurely", "unhurriedly", "steadily"],
            &["quickly", "rapidly", "swiftly"])),
        ("smoothly", adv("in an even and effortless manner",
            &["evenly", "effortlessly", "fluidly"],
            &["roughly", "awkwardly"])),
        ("softly", adv("in a quiet or gentle manner",
            &["quietly", "gently", "faintly"],
            &["loudly", "harshly"])),
        ("somewhat", adv("to a moderate extent or degree",
            &["rather", "fairly", "slightly"],
            &["completely"])),
        ("somewhere", adv("in or to an unspecified place",
            &["someplace", "anywhere"],
            &["nowhere"])),
        ("soon", adv("in or after a short time",
            &["shortly", "presently", "imminently", "quickly"],
            &["later", "eventually"])),
        ("suddenly", adv("quickly and unexpectedly",
            &["abruptly", "unexpectedly", "instantly", "all at once"],
            &["gradually", "slowly"])),
    ]
}
