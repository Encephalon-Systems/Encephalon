// patterns/numbers.rs - Number-related grammar patterns
// FIXED: Number phrases marked as Fragment, complete number sentences have verbs

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // NUMBER PHRASES - FRAGMENTS (not complete sentences)
    // These are noun phrases like "two cats", NOT complete sentences
    // =====================================================
    
    // Number + Singular Noun (for numbers = 1)
    lexicon.add_pattern_with_purpose("num_cardinal_noun_sg", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // Number + Plural Noun (for numbers > 1)
    lexicon.add_pattern_with_purpose("num_cardinal_noun_pl", vec![
        r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Fragment);
    
    // Number + Adjective + Singular Noun
    lexicon.add_pattern_with_purpose("num_cardinal_adj_noun_sg", vec![
        r(WordType::Number), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // Number + Adjective + Plural Noun
    lexicon.add_pattern_with_purpose("num_cardinal_adj_noun_pl", vec![
        r(WordType::Number), o(WordType::Adjective), r(WordType::NounPl)
    ], PatternPurpose::Fragment);
    
    // Determiner + Number + Noun
    lexicon.add_pattern_with_purpose("num_det_cardinal_noun", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // COMPLEX NUMBER PHRASES (hundreds, thousands) - FRAGMENTS
    // =====================================================
    
    // Number + hundred (e.g., "two hundred")
    lexicon.add_pattern_with_purpose("num_hundred", vec![
        r(WordType::Number), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + hundred + and + number (e.g., "two hundred and five")
    lexicon.add_pattern_with_purpose("num_hundred_and_number", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + hundred + number (e.g., "two hundred five" - American)
    lexicon.add_pattern_with_purpose("num_hundred_number", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + thousand (e.g., "five thousand")
    lexicon.add_pattern_with_purpose("num_thousand", vec![
        r(WordType::Number), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + thousand + hundred (e.g., "five thousand two hundred")
    lexicon.add_pattern_with_purpose("num_thousand_hundred", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + thousand + hundred + and + number
    lexicon.add_pattern_with_purpose("num_thousand_hundred_and", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number), 
        r(WordType::Conjunction), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + million
    lexicon.add_pattern_with_purpose("num_million", vec![
        r(WordType::Number), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number + billion
    lexicon.add_pattern_with_purpose("num_billion", vec![
        r(WordType::Number), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // ORDINAL NUMBER PHRASES - FRAGMENTS
    // =====================================================
    
    // Ordinal + Noun (always singular)
    lexicon.add_pattern_with_purpose("num_ordinal_noun", vec![
        r(WordType::Ordinal), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // Ordinal + Number + Noun
    lexicon.add_pattern_with_purpose("num_ordinal_cardinal_noun", vec![
        r(WordType::Ordinal), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Fragment);
    
    // The + Ordinal
    lexicon.add_pattern_with_purpose("num_ordinal_det", vec![
        r(WordType::Determiner), r(WordType::Ordinal)
    ], PatternPurpose::Fragment);
    
    // Ordinal range (e.g., "first to fifth")
    lexicon.add_pattern_with_purpose("num_ordinal_range_to", vec![
        r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Ordinal)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // FRACTION PHRASES - FRAGMENTS
    // =====================================================
    
    // Fraction alone
    lexicon.add_pattern_with_purpose("num_fraction_alone", vec![
        r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Fraction + of + noun
    lexicon.add_pattern_with_purpose("num_fraction_of_noun", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // Fraction + of + plural noun
    lexicon.add_pattern_with_purpose("num_fraction_of_noun_pl", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl)
    ], PatternPurpose::Fragment);
    
    // Fraction + noun (e.g., "half hour")
    lexicon.add_pattern_with_purpose("num_fraction_noun", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // PERCENTAGE PHRASES - FRAGMENTS
    // =====================================================
    
    // Percentages (e.g., "fifty percent")
    lexicon.add_pattern_with_purpose("num_percent", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // Percentages with of (e.g., "fifty percent of the population")
    lexicon.add_pattern_with_purpose("num_percent_of", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // DECIMAL PHRASES - FRAGMENTS
    // =====================================================
    
    // Decimals (e.g., "three point five")
    lexicon.add_pattern_with_purpose("num_decimal", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // NUMBER RANGE PHRASES - FRAGMENTS
    // =====================================================
    
    // Number range (e.g., "five to ten")
    lexicon.add_pattern_with_purpose("num_range_to", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number range with between
    lexicon.add_pattern_with_purpose("num_range_between", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Number range with from...to
    lexicon.add_pattern_with_purpose("num_range_from_to", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // Approximate numbers
    lexicon.add_pattern_with_purpose("num_approx_about", vec![
        r(WordType::Preposition), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    lexicon.add_pattern_with_purpose("num_approx_around", vec![
        r(WordType::Preposition), r(WordType::Number)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // COMPLETE SENTENCES WITH NUMBERS (require verbs)
    // =====================================================
    
    // Number + noun + verb (e.g., "Two cats sleep")
    lexicon.add_pattern_with_purpose("num_sentence_cardinal_noun_verb", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // Number + noun + be + adjective (e.g., "Two cats are tired")
    lexicon.add_pattern_with_purpose("num_sentence_cardinal_noun_be_adj", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // The + number + noun + verb (e.g., "The two cats sleep")
    lexicon.add_pattern_with_purpose("num_sentence_det_cardinal_noun_verb", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
}