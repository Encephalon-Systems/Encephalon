// src/lexicon/thesaurus/adverbs/f.rs - Adverb thesaurus data (F).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("faintly", adv("in a weak or slight manner; barely perceptibly",
            &["slightly", "dimly", "weakly"],
            &["strongly", "clearly"])),
        ("fairly", adv("in a just manner; to a moderate degree",
            &["justly", "reasonably", "moderately"],
            &["unfairly"])),
        ("fiercely", adv("in a violently aggressive or intense manner",
            &["ferociously", "savagely", "intensely"],
            &["gently", "mildly"])),
        ("finally", adv("after a long time, typically with difficulty",
            &["at last", "ultimately", "eventually", "lastly"],
            &["initially", "firstly"])),
        ("firmly", adv("in a strong, steady, and resolute manner",
            &["steadily", "securely", "resolutely"],
            &["loosely", "weakly"])),
        ("forever", adv("for all future time; endlessly",
            &["eternally", "perpetually", "always"],
            &["never", "briefly"])),
        ("forward", adv("toward the front; onward in time or place",
            &["onward", "ahead", "forth"],
            &["backward"])),
        ("freely", adv("without restriction or hindrance",
            &["openly", "liberally", "willingly"],
            &["reluctantly"])),
        ("frequently", adv("regularly or habitually; often",
            &["often", "regularly", "repeatedly", "commonly"],
            &["rarely", "seldom"])),
    ]
}
