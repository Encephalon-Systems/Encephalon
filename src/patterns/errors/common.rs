// patterns/errors/common.rs - Other common errors (priority 85)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Double negative ("I don't have nothing" → "I don't have anything")
    lexicon.add_pattern_with_priority("error_double_negative", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), 
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounSg)
    ], 85);
    
    // "Me go store" → should be "I go to the store"
    lexicon.add_pattern_with_priority("error_object_pronoun_as_subject", vec![
        r(WordType::PronounObj), r(WordType::VerbPl)
    ], 85);
    
    // "Him is happy" → should be "He is happy"
    lexicon.add_pattern_with_priority("error_object_pronoun_as_subject_be", vec![
        r(WordType::PronounObj), r(WordType::VerbBe)
    ], 85);
    
    // "Her went home" → should be "She went home"
    lexicon.add_pattern_with_priority("error_object_pronoun_as_subject_past", vec![
        r(WordType::PronounObj), r(WordType::VerbPast)
    ], 85);
    
    // "Me and John went" → should be "John and I went"
    lexicon.add_pattern_with_priority("error_me_and_subject", vec![
        r(WordType::PronounObj), r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbPast)
    ], 85);
    
    // "Could of" instead of "could have"
    lexicon.add_pattern_with_priority("error_could_of", vec![
        r(WordType::Auxiliary), r(WordType::Preposition)
    ], 85);
    
    // "Would of" instead of "would have"
    lexicon.add_pattern_with_priority("error_would_of", vec![
        r(WordType::Auxiliary), r(WordType::Preposition)
    ], 85);
    
    // "Should of" instead of "should have"
    lexicon.add_pattern_with_priority("error_should_of", vec![
        r(WordType::Auxiliary), r(WordType::Preposition)
    ], 85);
    
    // "Might of" instead of "might have"
    lexicon.add_pattern_with_priority("error_might_of", vec![
        r(WordType::Auxiliary), r(WordType::Preposition)
    ], 85);
    
    // "Must of" instead of "must have"
    lexicon.add_pattern_with_priority("error_must_of", vec![
        r(WordType::Auxiliary), r(WordType::Preposition)
    ], 85);
    
    // "Their going" instead of "They're going"
    lexicon.add_pattern_with_priority("error_their_for_theyre", vec![
        r(WordType::Determiner), r(WordType::VerbIng)
    ], 85);
    
    // "Your welcome" instead of "You're welcome"
    lexicon.add_pattern_with_priority("error_your_for_youre", vec![
        r(WordType::Determiner), r(WordType::Adjective)
    ], 85);
    
    // "Its raining" instead of "It's raining"
    lexicon.add_pattern_with_priority("error_its_for_its", vec![
        r(WordType::Determiner), r(WordType::VerbIng)
    ], 85);
}