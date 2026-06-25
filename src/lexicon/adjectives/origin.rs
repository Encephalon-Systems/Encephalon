// lexicon/adjectives/origin.rs - Origin/nationality adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    // Nationality/origin adjectives are conventionally capitalised, but the
    // validator downcases every sentence before tagging, so a capitalised key
    // ("British") could never match a downcased token ("british"). Store the
    // lowercase form so these adjectives are actually reachable. Multi-word
    // entries ("North American") stay as-is; they never tokenise-match anyway.
    for w in words {
        lexicon.add_word(&w.to_lowercase(), WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    count += add(lexicon, &[
        // Regional demonym adjectives harvested from the history_files corpus.
        "Silesian", "Bavarian", "Prussian", "Czech",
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

        // Historical German states common in WWII-era prose.
        "Bavarian", "Prussian", "Austrian",

        // Regional
        "Western", "Eastern", "Northern", "Southern", "Central",
        "Coastal", "Inland", "Rural", "Urban", "Suburban", "Metropolitan",
        "Provincial", "Local", "Regional", "National", "International",
        "Foreign", "Domestic", "Indigenous", "Native", "Local",
    ]);
    
    count
}