// patterns/interjections.rs

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Single word interjections
    lexicon.add_pattern_slots("interj_oh", vec![r(WordType::Unknown)]);
    lexicon.add_pattern_slots("interj_ah", vec![r(WordType::Unknown)]);
    lexicon.add_pattern_slots("interj_wow", vec![r(WordType::Unknown)]);
    lexicon.add_pattern_slots("interj_hey", vec![r(WordType::Unknown)]);
    lexicon.add_pattern_slots("interj_well", vec![r(WordType::Adverb)]);
    lexicon.add_pattern_slots("interj_so", vec![r(WordType::Adverb)]);
    
    // Interjection + sentence
    lexicon.add_pattern_slots("interj_oh_sentence", vec![
        r(WordType::Unknown), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("interj_wow_sentence", vec![
        r(WordType::Unknown), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)
    ]);
    
    lexicon.add_pattern_slots("interj_hey_sentence", vec![
        r(WordType::Unknown), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // Filled pauses
    lexicon.add_pattern_slots("interj_um", vec![r(WordType::Unknown)]);
    lexicon.add_pattern_slots("interj_er", vec![r(WordType::Unknown)]);
    lexicon.add_pattern_slots("interj_uh", vec![r(WordType::Unknown)]);
}