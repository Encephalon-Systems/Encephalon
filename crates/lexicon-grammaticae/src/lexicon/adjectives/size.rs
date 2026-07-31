// lexicon/adjectives/size.rs - Size adjectives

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
        // Basic size
        "big", "small", "large", "tiny", "huge", "little", "massive",
        "miniature", "enormous", "gigantic", "colossal", "immense",
        "vast", "minuscule", "microscopic", "macro", "compact",
        "spacious", "roomy", "cramped", "tight", "loose", "wide",
        "narrow", "broad", "thin", "thick", "deep", "shallow",
        
        // Relative size
        "bigger", "smaller", "larger", "tinier", "huger", "greater",
        "lesser", "major", "minor", "primary", "secondary", "tertiary",
        
        // Superlative size
        "biggest", "smallest", "largest", "tiniest", "hugest", "greatest",
        "least", "maximum", "minimum", "maximal", "minimal",
        
        // Descriptive size
        "oversized", "undersized", "life-sized", "full-sized", "half-sized",
        "medium", "moderate", "intermediate", "middling", "average",
        
        // Extreme sizes
        "astronomical", "cosmic", "mammoth", "behemoth", "leviathan",
        "infinitesimal", "negligible", "trivial", "insignificant", "nominal",
        
        // Dimensional specifics
        "towering", "soaring", "elevated", "lofty", "sky-high",
        "stunted", "dwarfed", "undersized", "diminutive", "petite",
        "expansive", "sweeping", "extensive", "far-reaching", "wide-ranging",
        
        // Comparative/descriptive
        "life-size", "full-scale", "half-scale", "miniature", "micro",
        "jumbo", "supersize", "king-size", "queen-size", "twin-size",
    ]);
    
    count
}