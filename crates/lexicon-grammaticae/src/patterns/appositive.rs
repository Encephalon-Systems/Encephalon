// patterns/appositive.rs - Appositive patterns
// FIXED: Only complete sentences with appositives

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPLETE SENTENCES WITH APPOSITIVES
    // =====================================================
    
    // Noun , noun , (restrictive appositive) + verb
    lexicon.add_pattern_with_purpose("appositive_noun_noun_verb", vec![
        r(WordType::NounSg), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Noun , determiner noun , + verb
    lexicon.add_pattern_with_purpose("appositive_noun_det_noun_verb", vec![
        r(WordType::NounSg), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Noun , determiner adjective noun , + verb
    lexicon.add_pattern_with_purpose("appositive_noun_det_adj_noun_verb", vec![
        r(WordType::NounSg), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Appositive in subject position with be-verb
    lexicon.add_pattern_with_purpose("appositive_subj_verb", vec![
        r(WordType::NounSg), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Appositive fragments (noun phrases without verbs)
    // =====================================================
}