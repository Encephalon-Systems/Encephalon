// src/lexicon/thesaurus/adverbs/c.rs - Adverb thesaurus data (C).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("calmly", adv("in a relaxed and unworried manner",
            &["serenely", "peacefully", "coolly", "composedly"],
            &["anxiously", "frantically"])),
        ("carefully", adv("in a way that avoids damage or error",
            &["cautiously", "attentively", "prudently", "meticulously"],
            &["carelessly", "recklessly"])),
        ("certainly", adv("without doubt; surely",
            &["definitely", "surely", "undoubtedly", "absolutely"],
            &["maybe", "perhaps", "possibly"])),
        ("clearly", adv("in a way that is easy to perceive or understand",
            &["plainly", "distinctly", "evidently", "obviously"],
            &["vaguely", "unclearly"])),
        ("closely", adv("in a careful and attentive manner; tightly",
            &["carefully", "attentively", "tightly"],
            &["loosely", "distantly"])),
        ("completely", adv("totally; in every way",
            &["totally", "entirely", "fully", "wholly", "utterly"],
            &["partially", "partly"])),
        ("constantly", adv("continuously over a period of time",
            &["continually", "perpetually", "incessantly", "always"],
            &["rarely", "occasionally"])),
    ]
}
