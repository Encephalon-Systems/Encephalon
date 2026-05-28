// patterns/questions/rhetorical.rs - Rhetorical questions (FRAGMENTS)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    
    lexicon.add_pattern_with_purpose("rhetorical_so_what", vec![
        r(WordType::Adverb), r(WordType::Determiner)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("rhetorical_now_what", vec![
        r(WordType::Adverb), r(WordType::Determiner)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("rhetorical_then_what", vec![
        r(WordType::Adverb), r(WordType::Determiner)
    ], fragment);
}