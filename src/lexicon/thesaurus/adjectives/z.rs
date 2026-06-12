// src/lexicon/thesaurus/adjectives/z.rs - Adjective thesaurus data (Z).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("zany", adj("amusingly unconventional and idiosyncratic",
            &["eccentric", "wacky", "madcap"],
            &["conventional", "staid"])),
        ("zealous", adj("showing great energy or enthusiasm for a cause",
            &["fervent", "ardent", "passionate"],
            &["apathetic", "indifferent"])),
        ("zestful", adj("full of energy and enthusiasm",
            &["lively", "spirited", "vigorous"],
            &["listless", "lethargic"])),
        ("zesty", adj("having a strong, pleasant, piquant flavor",
            &["tangy", "piquant", "spicy"],
            &["bland"])),
        ("zigzag", adj("having sharp alternating turns",
            &["jagged", "crooked", "serpentine"],
            &["straight"])),
        ("zinc", adj("made of or resembling zinc",
            &[],
            &[])),
        ("zippy", adj("bright, fresh, or lively",
            &["lively", "spirited", "energetic"],
            &["sluggish", "dull"])),
        ("zonal", adj("relating to or divided into zones",
            &["regional", "sectional"],
            &[])),
        ("zoological", adj("relating to animals or the study of animals",
            &["faunal", "animal"],
            &[])),
    ]
}
