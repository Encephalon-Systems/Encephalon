// src/lexicon/thesaurus/adverbs/j.rs - Adverb thesaurus data (J).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("just", adv("exactly; only a moment ago; simply",
            &["merely", "simply", "barely", "precisely"],
            &[])),
        ("jealously", adv("with resentment or possessive vigilance",
            &["enviously", "covetously", "possessively", "watchfully"],
            &["generously", "indifferently"])),
        ("jerkily", adv("with sudden, abrupt movements",
            &["spasmodically", "fitfully", "convulsively"],
            &["smoothly", "fluidly"])),
        ("jointly", adv("together; in combination with others",
            &["together", "collectively", "cooperatively", "mutually"],
            &["separately", "individually"])),
        ("jovially", adv("in a cheerful and friendly manner",
            &["cheerfully", "merrily", "genially", "good-humoredly"],
            &["morosely", "gloomily"])),
        ("joyfully", adv("with great joy and happiness",
            &["happily", "gleefully", "joyously", "elatedly"],
            &["sorrowfully", "miserably"])),
        ("joyously", adv("with exultant happiness",
            &["joyfully", "exultantly", "rapturously", "gleefully"],
            &["mournfully", "sadly"])),
        ("jubilantly", adv("with triumphant rejoicing",
            &["triumphantly", "exultantly", "elatedly", "rapturously"],
            &["despondently", "glumly"])),
        ("judiciously", adv("with good judgment and prudence",
            &["wisely", "prudently", "sensibly", "shrewdly"],
            &["recklessly", "rashly"])),
        ("justly", adv("in a fair and morally right manner",
            &["fairly", "equitably", "rightly", "deservedly"],
            &["unjustly", "unfairly"])),
    ]
}
