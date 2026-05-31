// patterns/quantifiers_expanded.rs - Expanded quantifier patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // QUANTIFIER + OF + DETERMINER + NOUN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("quant_many_of_the_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_some_of_the_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_most_of_the_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_all_of_the_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_none_of_the_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbSg)
    ], sentence.clone());
    
    // =====================================================
    // QUANTIFIER FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("quant_frag_many_of", vec![
        r(WordType::Determiner), r(WordType::Preposition)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("quant_frag_some_of", vec![
        r(WordType::Determiner), r(WordType::Preposition)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("quant_frag_most_of", vec![
        r(WordType::Determiner), r(WordType::Preposition)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("quant_frag_all_of", vec![
        r(WordType::Determiner), r(WordType::Preposition)
    ], fragment.clone());
    
    // =====================================================
    // QUANTIFIER + NOUN (without of)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("quant_many_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_several_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_various_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quant_numerous_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence);
}