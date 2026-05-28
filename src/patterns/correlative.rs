// patterns/correlative.rs - All patterns starting with Conjunction should be FRAGMENTS
// These are not complete sentences on their own

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // CORRELATIVE CONJUNCTION PATTERNS - FRAGMENTS
    // (These need surrounding context to be complete sentences)
    // =====================================================
    
    let fragment = PatternPurpose::Fragment;
    
    // Both...and
    lexicon.add_pattern_with_purpose("corr_both_and_nouns", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("corr_both_and_adjectives", vec![
        r(WordType::Conjunction), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective),
        r(WordType::VerbPl)
    ], fragment.clone());
    
    // Either...or
    lexicon.add_pattern_with_purpose("corr_either_or_nouns", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbSg)
    ], fragment.clone());
    
    // Neither...nor
    lexicon.add_pattern_with_purpose("corr_neither_nor_nouns", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbSg)
    ], fragment.clone());
    
    // Not only...but also
    lexicon.add_pattern_with_purpose("corr_not_only_but_also_adjectives", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::VerbPl)
    ], fragment);
}