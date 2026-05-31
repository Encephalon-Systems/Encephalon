// patterns/abbreviations.rs - Common abbreviations and acronyms
// These are FRAGMENTS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let valid_fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // COMMON ABBREVIATIONS (standalone)
    // =====================================================
    
    // e.g.
    lexicon.add_pattern_with_purpose("abbr_eg", vec![
        r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // i.e.
    lexicon.add_pattern_with_purpose("abbr_ie", vec![
        r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // etc.
    lexicon.add_pattern_with_purpose("abbr_etc", vec![
        r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // vs.
    lexicon.add_pattern_with_purpose("abbr_vs", vec![
        r(WordType::Preposition)
    ], valid_fragment.clone());
    
    // =====================================================
    // ABBREVIATIONS IN PHRASES
    // =====================================================
    
    // e.g. apples
    lexicon.add_pattern_with_purpose("abbr_eg_noun", vec![
        r(WordType::NounSg), r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // i.e. the problem
    lexicon.add_pattern_with_purpose("abbr_ie_det_noun", vec![
        r(WordType::NounSg), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // etc. etc.
    lexicon.add_pattern_with_purpose("abbr_etc_etc", vec![
        r(WordType::NounSg), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // TIME ABBREVIATIONS
    // =====================================================
    
    // a.m.
    lexicon.add_pattern_with_purpose("abbr_am", vec![
        r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // p.m.
    lexicon.add_pattern_with_purpose("abbr_pm", vec![
        r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // 5 a.m.
    lexicon.add_pattern_with_purpose("abbr_number_am", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // MEASUREMENT ABBREVIATIONS
    // =====================================================
    
    // 5 km
    lexicon.add_pattern_with_purpose("abbr_number_km", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // 10 lbs
    lexicon.add_pattern_with_purpose("abbr_number_lbs", vec![
        r(WordType::Number), r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // 100 m
    lexicon.add_pattern_with_purpose("abbr_number_m", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // 2 ft
    lexicon.add_pattern_with_purpose("abbr_number_ft", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // CURRENCY ABBREVIATIONS
    // =====================================================
    
    // $10
    lexicon.add_pattern_with_purpose("abbr_dollar_number", vec![
        r(WordType::NounSg), r(WordType::Number)
    ], valid_fragment.clone());
    
    // $10.50
    lexicon.add_pattern_with_purpose("abbr_dollar_decimal", vec![
        r(WordType::NounSg), r(WordType::Number)
    ], valid_fragment.clone());
    
    // 10 USD
    lexicon.add_pattern_with_purpose("abbr_number_usd", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // £5
    lexicon.add_pattern_with_purpose("abbr_pound_number", vec![
        r(WordType::NounSg), r(WordType::Number)
    ], valid_fragment.clone());
    
    // €10
    lexicon.add_pattern_with_purpose("abbr_euro_number", vec![
        r(WordType::NounSg), r(WordType::Number)
    ], valid_fragment);
}