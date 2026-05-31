// patterns/existential_expanded.rs - Expanded existential there patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // EXISTENTIAL WITH MODALS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("exist_there_must_be_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_can_be_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_might_be_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // EXISTENTIAL WITH QUANTIFIERS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("exist_there_are_many_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Determiner),
        o(WordType::Adjective), r(WordType::NounPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_is_a_lot_of_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_are_plenty_of_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::NounSg), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl)
    ], sentence.clone());
    
    // =====================================================
    // EXISTENTIAL WITH NEGATION
    // =====================================================
    
    lexicon.add_pattern_with_purpose("exist_there_is_no_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_are_no_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Adverb),
        o(WordType::Adjective), r(WordType::NounPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_isn't_any_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Determiner),
        o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // EXISTENTIAL WITH NUMBERS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("exist_there_are_number_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Number),
        o(WordType::Adjective), r(WordType::NounPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("exist_there_is_one_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Number),
        o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
}