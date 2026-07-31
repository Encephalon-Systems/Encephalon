// patterns/ellipsis.rs - Ellipsis patterns (complete sentences only)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPLETE ELLIPSIS SENTENCES
    // =====================================================
    
    // Subject + auxiliary + verb + ... and + subject + auxiliary
    lexicon.add_pattern_with_purpose("ellipsis_vp_than_aux", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary)
    ], PatternPurpose::Sentence);
    
    // Subject + verb + ... and + subject + auxiliary
    lexicon.add_pattern_with_purpose("ellipsis_vp_and_aux", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Auxiliary)
    ], PatternPurpose::Sentence);
    
    // Subject + verb + object + but + subject + auxiliary + not
    lexicon.add_pattern_with_purpose("ellipsis_vp_but_aux_not", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Auxiliary), r(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    // Determiner + noun + and + determiner (with verb)
    lexicon.add_pattern_with_purpose("ellipsis_np_and_det_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner),
        r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Ellipsis fragments (without verbs)
    // =====================================================
}