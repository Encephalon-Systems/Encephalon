// lexicon/adjectives/origin.rs - Origin/nationality adjectives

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
        // Continents/regions
        "African", "Asian", "European", "North American", "South American",
        "Antarctic", "Arctic", "Australian", "Oceanic", "Middle Eastern",
        "Latin American", "Central American", "Scandinavian", "Nordic",
        "Mediterranean", "Baltic", "Balkan", "Iberian", "Celtic",
        
        // Major countries
        "American", "British", "Canadian", "Mexican", "Chinese", "Japanese",
        "Korean", "Indian", "German", "French", "Italian", "Spanish",
        "Russian", "Brazilian", "Australian", "Egyptian", "Greek",
        "Turkish", "Iranian", "Iraqi", "Israeli", "Saudi Arabian",
        
        // Languages/ethnicities
        "English", "French", "German", "Spanish", "Italian", "Portuguese",
        "Dutch", "Swedish", "Norwegian", "Danish", "Finnish", "Polish",
        "Czech", "Hungarian", "Romanian", "Bulgarian", "Ukrainian",
        "Arabic", "Hebrew", "Persian", "Hindi", "Bengali", "Urdu",
        
        // Regional
        "Western", "Eastern", "Northern", "Southern", "Central",
        "Coastal", "Inland", "Rural", "Urban", "Suburban", "Metropolitan",
        "Provincial", "Local", "Regional", "National", "International",
        "Foreign", "Domestic", "Indigenous", "Native", "Local",
    ]);
    
    count
}