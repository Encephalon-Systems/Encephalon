// lexicon/adjectives/value.rs - Value/worth adjectives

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
        // Monetary value
        "expensive", "cheap", "costly", "affordable", "inexpensive",
        "priceless", "valuable", "precious", "worthless", "valueless",
        "overpriced", "underpriced", "reasonable", "fair", "steep",
        "exorbitant", "extravagant", "budget", "economy", "luxury",
        "discount", "sale", "marked-down", "clearance",
        
        // Worth/utility
        "useful", "useless", "helpful", "unhelpful", "beneficial",
        "advantageous", "disadvantageous", "productive", "counterproductive",
        "efficient", "inefficient", "effective", "ineffective",
        "practical", "impractical", "functional", "non-functional",
        "important", "unimportant", "significant", "insignificant",
        "necessary", "unnecessary", "essential", "non-essential",
        "vital", "critical", "crucial", "optional", "mandatory",
        
        // Quality value
        "high-quality", "low-quality", "premium", "standard", "inferior",
        "superior", "excellent", "mediocre", "poor", "exceptional",
        "outstanding", "remarkable", "unremarkable", "ordinary", "average",
        "subpar", "satisfactory", "unsatisfactory", "acceptable",
        "unacceptable", "adequate", "inadequate", "sufficient",
        
        // Additional value descriptors
        "invaluable", "indispensable", "irreplaceable", "consumable",
        "disposable", "reusable", "recyclable", "biodegradable",
        "sustainable", "renewable", "finite", "infinite", "limitless",
    ]);

    // Additional value/worth adjectives (expansion).
    count += add(lexicon, &[
        "cost-effective", "economical", "thrifty", "worthwhile", "lucrative",
        "gainful", "rewarding", "fruitful", "fruitless", "futile", "pointless",
        "meaningful", "meaningless", "negligible", "marginal", "nominal",
        "paramount", "pivotal", "dispensable", "redundant", "superfluous",
        "surplus", "obsolete", "outdated", "cutting-edge", "state-of-the-art",
        "top-notch", "first-rate", "second-rate", "world-class", "overrated",
        "underrated", "unbeatable", "matchless", "peerless", "unrivaled",
    ]);

    count
}