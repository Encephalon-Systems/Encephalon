// lexicon/adjectives/material.rs - Material adjectives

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
        // Metals
        "metal", "metallic", "iron", "steel", "stainless", "aluminum",
        "copper", "brass", "bronze", "gold", "golden", "silver", "platinum",
        "titanium", "nickel", "zinc", "lead", "tin", "alloy",
        
        // Wood
        "wooden", "wood", "oak", "maple", "pine", "cedar", "mahogany",
        "walnut", "cherry", "birch", "bamboo", "teak", "ebony",
        
        // Fabrics
        "cotton", "woolen", "silk", "satin", "velvet", "linen", "denim",
        "leather", "fur", "furry", "fleece", "nylon", "polyester",
        "rayon", "spandex", "lycra", "cashmere", "suede", "canvas",
        
        // Natural materials
        "stone", "rocky", "granite", "marble", "limestone", "sandstone",
        "clay", "ceramic", "porcelain", "glass", "glassy", "crystal",
        "diamond", "gem", "jewel", "ivory", "bone", "horn", "shell",
        "coral", "pearl", "amber", "jade", "ruby", "emerald", "sapphire",
        
        // Synthetic materials
        "plastic", "rubber", "foam", "carbon", "fiberglass", "graphite",
        "silicon", "synthetic", "artificial", "man-made", "composite",
        
        // Other materials
        "paper", "cardboard", "wax", "resin", "latex", "vinyl", "leather",
        "felt", "flannel", "chiffon", "organza", "tweed", "corduroy",
        
        // Material properties
        "flexible", "rigid", "elastic", "malleable", "ductile", "brittle",
        "durable", "fragile", "sturdy", "flimsy", "hardy", "delicate",
        "waterproof", "water-resistant", "weatherproof", "fireproof",
        "rustproof", "tarnish-resistant", "scratch-resistant", "break-resistant",
    ]);
    
    count
}