// lexicon/adjectives/relational.rs - Relational/comparative adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    count += add(lexicon, &[
        // Positional
        "left", "right", "center", "middle", "top", "bottom", "front",
        "back", "side", "inner", "outer", "internal", "external",
        "interior", "exterior", "north", "south", "east", "west",
        "northern", "southern", "eastern", "western", "central",
        
        // Relational
        "same", "different", "similar", "identical", "opposite",
        "equal", "unequal", "equivalent", "comparable", "incomparable",
        "relative", "absolute", "respective", "corresponding",
        "related", "unrelated", "connected", "disconnected",
        
        // Comparative
        "better", "worse", "greater", "lesser", "higher", "lower",
        "superior", "inferior", "preferable", "desirable", "undesirable",
        "comparable", "incomparable", "parallel", "perpendicular",
        
        // Ownership/possession
        "own", "personal", "private", "public", "shared", "communal",
        "individual", "collective", "joint", "separate", "common",
        
        // Logical
        "true", "false", "correct", "incorrect", "right", "wrong",
        "accurate", "inaccurate", "precise", "imprecise", "exact",
        "approximate", "certain", "uncertain", "sure", "doubtful",
        "likely", "unlikely", "probable", "improbable", "possible",
        "impossible", "definite", "indefinite", "clear", "unclear",
    ]);
    
    count
}