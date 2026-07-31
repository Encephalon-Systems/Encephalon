// patterns/modal_perfect.rs - Modal perfect patterns (must have done, could have been)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // MODAL + HAVE + PAST PARTICIPLE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("modal_perfect_must_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_could_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_might_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_should_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_would_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_could_have_been_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_must_have_been_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // NEGATIVE MODAL PERFECT
    // =====================================================
    
    lexicon.add_pattern_with_purpose("modal_perfect_couldnt_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_shouldnt_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("modal_perfect_wouldnt_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence);
}