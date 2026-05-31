// patterns/comparatives_proportional.rs - Proportional comparative patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // THE MORE...THE MORE (proportional)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prop_the_more_adj_the_more_adj", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::VerbBe), r(WordType::PronounSubj)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("prop_the_more_noun_the_more_noun", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::NounSg),
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::PronounSubj)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("prop_the_less_adj_the_less_adj", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::VerbPl), r(WordType::PronounSubj)
    ], sentence.clone());
    
    // =====================================================
    // THE MORE...THE BETTER (fixed pattern)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prop_the_more_the_better", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::VerbBe), r(WordType::PronounSg3)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("prop_the_sooner_the_better", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::VerbBe), r(WordType::PronounSg3)
    ], sentence.clone());
    
    // =====================================================
    // THE MORE...THE LESS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prop_the_more_adj_the_less_adj", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::VerbSg), r(WordType::PronounSubj)
    ], sentence);
}