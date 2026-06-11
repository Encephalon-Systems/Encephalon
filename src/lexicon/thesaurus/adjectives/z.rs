// src/lexicon/thesaurus/adjectives/z.rs - Adjective thesaurus data (Z).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("zesty", adj("having a strong, pleasant, piquant flavor",
            &["tangy", "piquant", "spicy"],
            &["bland"])),
        ("zealous", adj("showing great energy or enthusiasm for a cause",
            &["fervent", "ardent", "passionate"],
            &["apathetic", "indifferent"])),
        ("zany", adj("amusingly unconventional and idiosyncratic",
            &["eccentric", "wacky", "madcap"],
            &["conventional", "staid"])),
        ("zippy", adj("bright, fresh, or lively",
            &["lively", "spirited", "energetic"],
            &["sluggish", "dull"])),
        ("zonal", adj("relating to or divided into zones",
            &["regional", "sectional"],
            &[])),
    ]
}
