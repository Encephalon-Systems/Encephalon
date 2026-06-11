// src/lexicon/thesaurus/verbs/q.rs - Verb thesaurus entries: Q.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("quench", verb("satisfy thirst; extinguish",
            &["slake", "satisfy", "extinguish", "douse"],
            &["kindle"])),
        ("quiver", verb("tremble or shake with a slight motion",
            &["tremble", "shiver", "shudder", "quaver"],
            &[])),
        ("quarrel", verb("have an angry argument",
            &["argue", "squabble", "bicker", "feud"],
            &["agree"])),
        ("quell", verb("put an end to, typically by force; subdue",
            &["suppress", "subdue", "quash", "stifle"],
            &["incite"])),
        ("quibble", verb("argue about a trivial matter",
            &["nitpick", "cavil", "split hairs"],
            &[])),
        ("quote", verb("repeat words from a source; state a price",
            &["cite", "repeat", "recite", "reference"],
            &[])),
        ("quit", verb("leave or stop doing something",
            &["resign", "abandon", "cease"],
            &["continue", "stay"])),
    ]
}
