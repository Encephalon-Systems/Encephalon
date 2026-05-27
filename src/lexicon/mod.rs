// lexicon/adverbs/mod.rs - Adverb module

mod manner;
mod time;
mod place;
mod degree;
mod frequency;
mod connective;
mod affirmation;

use super::Lexicon;

pub fn load_adverbs(lexicon: &mut Lexicon) {
    println!("   Loading adverbs...");
    
    let manner_count = manner::load(lexicon);
    let time_count = time::load(lexicon);
    let place_count = place::load(lexicon);
    let degree_count = degree::load(lexicon);
    let frequency_count = frequency::load(lexicon);
    let connective_count = connective::load(lexicon);
    let affirmation_count = affirmation::load(lexicon);
    
    let total = manner_count + time_count + place_count + degree_count + 
                frequency_count + connective_count + affirmation_count;
    
    println!("   ✓ Loaded {} adverbs (manner: {}, time: {}, place: {}, degree: {}, frequency: {}, connective: {}, affirmation: {})",
             total, manner_count, time_count, place_count, degree_count, 
             frequency_count, connective_count, affirmation_count);
}