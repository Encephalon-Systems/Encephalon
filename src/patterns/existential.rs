// patterns/existential.rs - There is/are patterns
// FIXED: All patterns require a noun phrase after the verb
// Removed "There is", "There are" without complements

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // EXISTENTIAL SENTENCES (There is/are + noun phrase)
    // MUST have a noun phrase after the verb
    // =====================================================
    
    // "There is a cat"
    lexicon.add_pattern_with_purpose("existential_there_is_det_noun_sg", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // "There are cats"
    lexicon.add_pattern_with_purpose("existential_there_are_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::NounPl)
    ], PatternPurpose::Sentence);
    
    // "There is a big cat"
    lexicon.add_pattern_with_purpose("existential_there_is_det_adj_noun_sg", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Determiner), 
        r(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // "There are big cats"
    lexicon.add_pattern_with_purpose("existential_there_are_adj_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Adjective), r(WordType::NounPl)
    ], PatternPurpose::Sentence);
    
    // "There is a cat in the house"
    lexicon.add_pattern_with_purpose("existential_there_is_det_noun_sg_prep_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // "There are cats in the house"
    lexicon.add_pattern_with_purpose("existential_there_are_noun_pl_prep_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::NounPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Past tense existential
    // "There was a cat"
    lexicon.add_pattern_with_purpose("existential_there_was_det_noun_sg", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // "There were cats"
    lexicon.add_pattern_with_purpose("existential_there_were_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::NounPl)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Patterns without noun phrases
    // - "There is" (no complement)
    // - "There are" (no complement)
    // - "There was" (no complement)
    // - "There were" (no complement)
    // These are fragments, not complete sentences
    // =====================================================
}