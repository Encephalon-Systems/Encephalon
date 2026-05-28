// patterns/interjections.rs - Interjections (FRAGMENTS, not sentences)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let purpose = PatternPurpose::Fragment;
    
    // Single word interjections
    lexicon.add_pattern_with_purpose("interj_oh", vec![
        r(WordType::Interjection)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_ah", vec![
        r(WordType::Interjection)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_wow", vec![
        r(WordType::Interjection)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_hey", vec![
        r(WordType::Interjection)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_well", vec![
        r(WordType::Adverb)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_so", vec![
        r(WordType::Adverb)
    ], purpose.clone());
    
    // Interjection + sentence - FRAGMENT
    lexicon.add_pattern_with_purpose("interj_oh_sentence", vec![
        r(WordType::Interjection), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_wow_sentence", vec![
        r(WordType::Interjection), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_hey_sentence", vec![
        r(WordType::Interjection), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], purpose.clone());
    
    // Filled pauses
    lexicon.add_pattern_with_purpose("interj_um", vec![
        r(WordType::Interjection)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_er", vec![
        r(WordType::Interjection)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("interj_uh", vec![
        r(WordType::Interjection)
    ], purpose.clone());
}