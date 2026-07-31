// patterns/parenthetical.rs - Parenthetical expression patterns
// FIXED: Only complete sentences with parentheticals

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPLETE SENTENCES WITH PARENTHETICALS
    // =====================================================
    
    // Subject , parenthetical , verb
    lexicon.add_pattern_with_purpose("parenthetical_subj_adv_verb", vec![
        r(WordType::NounSg), r(WordType::Adverb), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Subject , adverb , be-verb + complement
    lexicon.add_pattern_with_purpose("parenthetical_subj_adv_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb), 
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // Beginning parenthetical
    lexicon.add_pattern_with_purpose("parenthetical_initial_adv", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // End parenthetical
    lexicon.add_pattern_with_purpose("parenthetical_final_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // However as parenthetical
    lexicon.add_pattern_with_purpose("parenthetical_however", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Incomplete parenthetical patterns
    // =====================================================
}