// src/lexicon/thesaurus/verbs/z.rs - Verb thesaurus entries: Z.

use super::super::{verb, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("zigzag", verb("move with sharp alternating turns",
            &["weave", "crisscross", "wind", "meander"],
            &[])),
        ("zap", verb("destroy or strike suddenly; move fast",
            &["blast", "strike", "obliterate", "zoom"],
            &[])),
        ("zero", verb("adjust to or focus on a point",
            &["target", "aim", "focus", "home in"],
            &[])),
        ("zest", verb("add piquancy or flavor to",
            &["flavor", "spice", "enliven", "season"],
            &[])),
        ("zing", verb("move swiftly with a high humming sound",
            &["whiz", "zoom", "speed", "hum"],
            &[])),
        ("zip", verb("fasten with a zipper; move at high speed",
            &["fasten", "close", "speed", "zoom"],
            &["unzip"])),
        ("zipper", verb("fasten or close with a zipper",
            &["zip", "fasten", "close"],
            &["unzip"])),
        ("zombify", verb("make lethargic or unresponsive",
            &["deaden", "numb", "stupefy"],
            &[])),
        ("zone", verb("divide into areas for particular uses",
            &["divide", "partition", "section", "designate"],
            &[])),
        ("zoom", verb("move or rise very rapidly",
            &["speed", "race", "rocket", "whiz"],
            &[])),
        ("zincify", verb("coat or impregnate with zinc",
            &["galvanize", "coat", "plate"],
            &[])),
        ("zonk", verb("stun, stupefy, or strike heavily",
            &["stun", "stupefy", "knock", "daze"],
            &[])),
    ]
}
