// lexicon/adjectives/shape.rs - Shape adjectives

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
        // Basic shapes
        "round", "square", "oval", "circular", "triangular", "rectangular",
        "spherical", "cylindrical", "conical", "pyramidal", "cubic",
        "flat", "curved", "straight", "bent", "twisted", "crooked",
        
        // Complex shapes
        "heart-shaped", "star-shaped", "crescent", "spiral", "helical",
        "hexagonal", "octagonal", "pentagonal", "diamond-shaped",
        "irregular", "regular", "symmetrical", "asymmetrical",
        
        // Shape qualities
        "rounded", "pointed", "sharp", "blunt", "smooth", "rough",
        "even", "uneven", "level", "uneven", "sloped", "steep",
        "wavy", "zigzag", "jagged", "serrated", "saw-toothed",
        
        // Dimensional
        "2d", "three-dimensional", "3d", "flat", "hollow", "solid",
        "concave", "convex", "domed", "arched", "vaulted",
    ]);
    
    count
}