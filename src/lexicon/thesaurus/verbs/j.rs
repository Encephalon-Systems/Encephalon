// src/lexicon/thesaurus/verbs/j.rs - Verb thesaurus entries: J.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("jump", verb("push oneself off a surface into the air",
            &["leap", "bound", "hop", "spring", "vault"],
            &[])),
        ("jolt", verb("push or shake abruptly",
            &["jerk", "jar", "bump", "startle"],
            &[])),
        ("justify", verb("show to be right or reasonable",
            &["warrant", "defend", "vindicate", "rationalize"],
            &[])),
        ("jab", verb("poke or thrust sharply",
            &["poke", "prod", "stab", "thrust"],
            &[])),
        ("jeer", verb("make rude and mocking remarks",
            &["mock", "taunt", "scoff", "heckle"],
            &["cheer", "applaud"])),
        ("jest", verb("speak or act in a joking manner",
            &["joke", "quip", "banter", "kid"],
            &[])),
        ("jostle", verb("push or bump against in a crowd",
            &["shove", "elbow", "bump", "nudge"],
            &[])),
        ("juggle", verb("keep several objects in motion; manage at once",
            &["balance", "manage", "handle", "alternate"],
            &[])),
        ("jumble", verb("mix up in a confused way",
            &["muddle", "scramble", "disorder", "tangle"],
            &["sort", "order"])),
        ("join", verb("connect or come together",
            &["unite", "link", "merge"],
            &["separate", "divide"])),
        ("joke", verb("make humorous remarks",
            &["jest", "quip", "banter"],
            &[])),
        ("judge", verb("form an opinion; adjudicate",
            &["assess", "evaluate", "appraise"],
            &[])),
    ]
}
