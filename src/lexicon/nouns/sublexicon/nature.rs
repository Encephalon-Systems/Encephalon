// lexicon/nouns/sublexicon/nature.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    add(lexicon, &[
        // Celestial & atmosphere
        "sun", "moon", "star", "sky",
        "cloud", "rain", "snow", "wind", "storm",
        "rainbow", "thunder", "lightning",
        "fog", "mist", "dew", "hail", "frost",

        // Terrain & earth materials
        "earth", "rock", "stone", "sand", "mud",
        "soil", "clay", "coal",
        "volcano", "earthquake",

        // Water
        "river", "lake", "sea", "pond", "stream",
        "spring", "waterfall", "wave",
        "flood", "drought",

        // Weather phenomena
        "hurricane", "tornado",

        // Fire & light
        "fire", "ice", "light", "shadow", "smoke", "dust",

        // Plants & flora
        "seed", "leaf", "branch", "root", "bark", "thorn",
        "grass", "plant", "bush", "flower", "tree",
        "moss", "fern", "coral",

        // Minerals & materials
        "iron", "gold", "silver", "copper",
        "diamond", "crystal",

        // Other natural objects
        "fossil", "shell", "air",
    ]);
}