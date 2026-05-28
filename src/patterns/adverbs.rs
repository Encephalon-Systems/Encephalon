// patterns/adverbs.rs - Adverb patterns
// Adverbs alone or as phrase starters are FRAGMENTS
// Adverbs within sentences are handled by other patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    
    // =====================================================
    // SINGLE ADVERBS - FRAGMENTS
    // (e.g., "Quickly.", "Slowly.", "Unfortunately.")
    // =====================================================
    
    lexicon.add_pattern_with_purpose("adv_single", vec![
        r(WordType::Adverb)
    ], fragment.clone());
    
    // =====================================================
    // ADVERB PHRASES - FRAGMENTS
    // (e.g., "Very quickly.", "Quite slowly.")
    // =====================================================
    
    lexicon.add_pattern_with_purpose("adv_adv_phrase", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], fragment.clone());
    
    // =====================================================
    // ADVERB + ADJECTIVE - FRAGMENTS
    // (e.g., "Very happy.", "Quite beautiful.")
    // =====================================================
    
    lexicon.add_pattern_with_purpose("adv_adj_phrase", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], fragment);
    
    // =====================================================
    // NOTE: Complete sentences with adverbs are handled by
    // other pattern files (copular, transitive, progressive, etc.)
    // where adverbs appear as optional slots.
    // =====================================================
}