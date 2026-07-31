// patterns/ellipsis_expanded.rs - Expanded ellipsis patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // VERB PHRASE ELLIPSIS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ellipsis_vp_and_do", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ellipsis_vp_but_do", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence.clone());
    
    // =====================================================
    // NOUN PHRASE ELLIPSIS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ellipsis_np_after_prep", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner)
    ], sentence.clone());
    
    // =====================================================
    // GAPPING
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ellipsis_gapping_and", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ellipsis_gapping_but", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // STRIPPING
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ellipsis_stripping_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // SLUICING
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ellipsis_sluicing_wh", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], sentence.clone());
}