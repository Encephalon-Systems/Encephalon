// patterns/numbers.rs - Number-related grammar patterns (expanded)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // VALID NUMBER AGREEMENT PATTERNS
    // =====================================================
    
    // Number + Singular Noun (for numbers = 1)
    lexicon.add_pattern_slots("num_cardinal_noun_sg", vec![
        r(WordType::Number), r(WordType::NounSg)
    ]);
    
    // Number + Plural Noun (for numbers > 1)
    lexicon.add_pattern_slots("num_cardinal_noun_pl", vec![
        r(WordType::Number), r(WordType::NounPl)
    ]);
    
    // Number + Adjective + Singular Noun
    lexicon.add_pattern_slots("num_cardinal_adj_noun_sg", vec![
        r(WordType::Number), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Number + Adjective + Plural Noun
    lexicon.add_pattern_slots("num_cardinal_adj_noun_pl", vec![
        r(WordType::Number), o(WordType::Adjective), r(WordType::NounPl)
    ]);
    
    // Determiner + Number + Noun
    lexicon.add_pattern_slots("num_det_cardinal_noun", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl)
    ]);
    
    // =====================================================
    // ERROR PATTERNS FOR NUMBER AGREEMENT (High Priority)
    // =====================================================
    
    // Error: "one" + Plural Noun
    lexicon.add_pattern_with_priority("error_one_plural_noun", vec![
        r(WordType::Number), r(WordType::NounPl)
    ], 100);
    
    // Error: Plural number (>1) + Singular Noun
    lexicon.add_pattern_with_priority("error_plural_number_singular_noun", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], 100);
    
    // =====================================================
    // COMPLEX NUMBER PATTERNS (hundreds, thousands)
    // =====================================================
    
    // Number + hundred (e.g., "two hundred")
    lexicon.add_pattern_slots("num_hundred", vec![
        r(WordType::Number), r(WordType::Number)
    ]);
    
    // Number + hundred + and + number (e.g., "two hundred and five")
    lexicon.add_pattern_slots("num_hundred_and_number", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ]);
    
    // Number + hundred + number (e.g., "two hundred five" - American)
    lexicon.add_pattern_slots("num_hundred_number", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ]);
    
    // Number + thousand (e.g., "five thousand")
    lexicon.add_pattern_slots("num_thousand", vec![
        r(WordType::Number), r(WordType::Number)
    ]);
    
    // Number + thousand + hundred (e.g., "five thousand two hundred")
    lexicon.add_pattern_slots("num_thousand_hundred", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ]);
    
    // Number + thousand + hundred + and + number
    lexicon.add_pattern_slots("num_thousand_hundred_and", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number), 
        r(WordType::Conjunction), r(WordType::Number)
    ]);
    
    // Number + million
    lexicon.add_pattern_slots("num_million", vec![
        r(WordType::Number), r(WordType::Number)
    ]);
    
    // Number + billion
    lexicon.add_pattern_slots("num_billion", vec![
        r(WordType::Number), r(WordType::Number)
    ]);
    
    // =====================================================
    // ORDINAL NUMBER PATTERNS
    // =====================================================
    
    // Ordinal + Noun (always singular)
    lexicon.add_pattern_slots("num_ordinal_noun", vec![
        r(WordType::Ordinal), r(WordType::NounSg)
    ]);
    
    // Ordinal + Number + Noun
    lexicon.add_pattern_slots("num_ordinal_cardinal_noun", vec![
        r(WordType::Ordinal), r(WordType::Number), r(WordType::NounPl)
    ]);
    
    // The + Ordinal
    lexicon.add_pattern_slots("num_ordinal_det", vec![
        r(WordType::Determiner), r(WordType::Ordinal)
    ]);
    
    // Ordinal range (e.g., "first to fifth")
    lexicon.add_pattern_slots("num_ordinal_range_to", vec![
        r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Ordinal)
    ]);
    
    // Ordinal range with through
    lexicon.add_pattern_slots("num_ordinal_range_through", vec![
        r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Ordinal)
    ]);
    
    // =====================================================
    // FRACTION PATTERNS
    // =====================================================
    
    // Fraction alone
    lexicon.add_pattern_slots("num_fraction_alone", vec![
        r(WordType::Number)
    ]);
    
    // Fraction + of + noun
    lexicon.add_pattern_slots("num_fraction_of_noun", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Fraction + of + plural noun
    lexicon.add_pattern_slots("num_fraction_of_noun_pl", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl)
    ]);
    
    // Fraction + noun (e.g., "half hour")
    lexicon.add_pattern_slots("num_fraction_noun", vec![
        r(WordType::Number), r(WordType::NounSg)
    ]);
    
    // Fraction comparison (e.g., "half as many as")
    lexicon.add_pattern_slots("num_fraction_as_many_as", vec![
        r(WordType::Number), r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction)
    ]);
    
    // Twice as much (multiplication comparison)
    lexicon.add_pattern_slots("num_twice_as_much", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // Three times as much
    lexicon.add_pattern_slots("num_times_as_much", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // =====================================================
    // PERCENTAGE PATTERNS
    // =====================================================
    
    // Percentages (e.g., "fifty percent")
    lexicon.add_pattern_slots("num_percent", vec![
        r(WordType::Number), r(WordType::NounSg)
    ]);
    
    // Percentages with of (e.g., "fifty percent of the population")
    lexicon.add_pattern_slots("num_percent_of", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), 
        r(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Percentage comparison (e.g., "10% more than")
    lexicon.add_pattern_slots("num_percent_more_than", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Adjective), r(WordType::Conjunction)
    ]);
    
    // =====================================================
    // DECIMAL PATTERNS
    // =====================================================
    
    // Decimals (e.g., "three point five")
    lexicon.add_pattern_slots("num_decimal", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Number)
    ]);
    
    // Decimals with more digits (e.g., "three point one four")
    lexicon.add_pattern_slots("num_decimal_long", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Number), r(WordType::Number)
    ]);
    
    // =====================================================
    // NUMBER RANGE PATTERNS
    // =====================================================
    
    // Number range (e.g., "five to ten")
    lexicon.add_pattern_slots("num_range_to", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ]);
    
    // Number range with through
    lexicon.add_pattern_slots("num_range_through", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ]);
    
    // Number range with between
    lexicon.add_pattern_slots("num_range_between", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ]);
    
    // Number range with from...to
    lexicon.add_pattern_slots("num_range_from_to", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ]);
    
    // Approximate numbers
    lexicon.add_pattern_slots("num_approx_about", vec![
        r(WordType::Preposition), r(WordType::Number)
    ]);
    
    lexicon.add_pattern_slots("num_approx_around", vec![
        r(WordType::Preposition), r(WordType::Number)
    ]);
    
    lexicon.add_pattern_slots("num_approx_approximately", vec![
        r(WordType::Adverb), r(WordType::Number)
    ]);
    
    lexicon.add_pattern_slots("num_approx_roughly", vec![
        r(WordType::Adverb), r(WordType::Number)
    ]);
    
    // =====================================================
    // NUMBER SEQUENCE PATTERNS
    // =====================================================
    
    // Number sequence (e.g., "one two three")
    lexicon.add_pattern_slots("num_sequence_three", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ]);
    
    // Number sequence with commas (e.g., "one, two, three")
    lexicon.add_pattern_slots("num_sequence_with_commas", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ]);
    
    // =====================================================
    // NUMBER IDENTIFIER PATTERNS
    // =====================================================
    
    // Number as identifier (e.g., "room 101")
    lexicon.add_pattern_slots("num_identifier", vec![
        r(WordType::NounSg), r(WordType::Number)
    ]);
    
    // Number as identifier with multiple digits
    lexicon.add_pattern_slots("num_identifier_long", vec![
        r(WordType::NounSg), r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ]);
    
    // =====================================================
    // MATH EXPRESSION PATTERNS
    // =====================================================
    
    // Number plus number
    lexicon.add_pattern_slots("num_math_plus", vec![
        r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ]);
    
    // Number minus number
    lexicon.add_pattern_slots("num_math_minus", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ]);
    
    // Number times number
    lexicon.add_pattern_slots("num_math_times", vec![
        r(WordType::Number), r(WordType::VerbPl), r(WordType::Number)
    ]);
    
    // Number divided by number
    lexicon.add_pattern_slots("num_math_divided", vec![
        r(WordType::Number), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Number)
    ]);
    
    // Number equals number
    lexicon.add_pattern_slots("num_math_equals", vec![
        r(WordType::Number), r(WordType::VerbSg), r(WordType::Number)
    ]);
    
    // Math expression: number plus number equals number
    lexicon.add_pattern_slots("num_math_expression", vec![
        r(WordType::Number), r(WordType::Conjunction), r(WordType::Number), 
        r(WordType::VerbSg), r(WordType::Number)
    ]);
    
    // =====================================================
    // TIME/AGE PATTERNS WITH NUMBERS
    // =====================================================
    
    // Age (e.g., "five years old")
    lexicon.add_pattern_slots("num_age_years_old", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Adjective)
    ]);
    
    // Age (e.g., "five-year-old")
    lexicon.add_pattern_slots("num_age_hyphenated", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Adjective)
    ]);
    
    // Time with o'clock (e.g., "five o'clock")
    lexicon.add_pattern_slots("num_time_o_clock", vec![
        r(WordType::Number), r(WordType::NounSg)
    ]);
    
    // Time with hour (e.g., "five hour")
    lexicon.add_pattern_slots("num_time_hour", vec![
        r(WordType::Number), r(WordType::NounSg)
    ]);
    
    // Price (e.g., "five dollars")
    lexicon.add_pattern_slots("num_price_dollars", vec![
        r(WordType::Number), r(WordType::NounPl)
    ]);
    
    // Price with cents (e.g., "five dollars and fifty cents")
    lexicon.add_pattern_slots("num_price_dollars_cents", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Conjunction), 
        r(WordType::Number), r(WordType::NounPl)
    ]);

    // Ordinal ranges
    lexicon.add_pattern_slots("num_ordinal_range", vec![
        r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Ordinal)
    ]);

    // Percentage comparison
    lexicon.add_pattern_slots("num_percent_more_than", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Adjective), r(WordType::Conjunction)
    ]);

    // Twice/three times as much
    lexicon.add_pattern_slots("num_twice_as_much", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ]);

    lexicon.add_pattern_slots("num_times_as_much", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Adverb), r(WordType::Adjective)
    ]);

    // Half as many as
    lexicon.add_pattern_slots("num_half_as_many", vec![
        r(WordType::NounSg), r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction)
    ]);

    // Approximate ranges
    lexicon.add_pattern_slots("num_approx_between", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ]);

    lexicon.add_pattern_slots("num_approx_around", vec![
        r(WordType::Preposition), r(WordType::Number)
    ]);

}

pub fn get_error_message(pattern_name: &str, words: &[String]) -> Option<String> {
    match pattern_name {
        "error_one_plural_noun" => {
            if words.len() >= 2 {
                Some(format!("Number agreement error: '{}' requires a singular noun, but '{}' is plural. Use '{} {}' instead.",
                    words[0], words[1], words[0], singular_form(&words[1])))
            } else {
                Some("Number agreement error: 'one' requires a singular noun.".to_string())
            }
        }
        "error_plural_number_singular_noun" => {
            if words.len() >= 2 {
                Some(format!("Number agreement error: '{}' requires a plural noun, but '{}' is singular. Use '{} {}' instead.",
                    words[0], words[1], words[0], plural_form(&words[1])))
            } else {
                Some("Number agreement error: Numbers greater than one require plural nouns.".to_string())
            }
        }
        _ => None
    }
}

fn singular_form(plural: &str) -> String {
    if plural.ends_with("ies") {
        format!("{}y", &plural[..plural.len() - 3])
    } else if plural.ends_with("ves") {
        format!("{}f", &plural[..plural.len() - 3])
    } else if plural.ends_with("es") {
        plural[..plural.len() - 2].to_string()
    } else if plural.ends_with('s') {
        plural[..plural.len() - 1].to_string()
    } else {
        plural.to_string()
    }
}

fn plural_form(singular: &str) -> String {
    if singular.ends_with('y') && !singular.ends_with("ay") && !singular.ends_with("ey") && !singular.ends_with("oy") && !singular.ends_with("uy") {
        format!("{}ies", &singular[..singular.len() - 1])
    } else if singular.ends_with('s') || singular.ends_with("sh") || singular.ends_with("ch") || singular.ends_with('x') || singular.ends_with('z') {
        format!("{}es", singular)
    } else if singular.ends_with('f') && !singular.ends_with("ff") {
        format!("{}ves", &singular[..singular.len() - 1])
    } else if singular.ends_with("fe") {
        format!("{}ves", &singular[..singular.len() - 2])
    } else {
        format!("{}s", singular)
    }
}