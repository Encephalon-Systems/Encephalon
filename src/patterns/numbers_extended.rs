// patterns/numbers_extended.rs - Extended number patterns for complex number phrases
// These patterns handle cardinal, ordinal, and fractional numbers in context

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let fragment_purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // CARDINAL NUMBER + NOUN PHRASES (additional variations)
    // =====================================================
    
    // Number + hundred/thousand + noun
    lexicon.add_pattern_with_purpose("num_cardinal_scale_noun", vec![
        r(WordType::Number), r(WordType::Number), o(WordType::Adjective), r(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // Number + million/billion + noun
    lexicon.add_pattern_with_purpose("num_cardinal_million_noun", vec![
        r(WordType::Number), r(WordType::Number), o(WordType::Adjective), r(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // Complex number with "and" (British style)
    lexicon.add_pattern_with_purpose("num_hundred_and_ten_noun", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number), o(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // Determiner + number + hundred + noun
    lexicon.add_pattern_with_purpose("num_det_number_hundred_noun", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::Number), r(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // =====================================================
    // ORDINAL NUMBER PHRASES (beyond numbers.rs)
    // =====================================================
    
    // The first person to arrive
    lexicon.add_pattern_with_purpose("ord_phrase_det_ord_noun_to_verb", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl)
    ], fragment_purpose.clone());
    
    // My second choice
    lexicon.add_pattern_with_purpose("ord_phrase_poss_ord_noun", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // The third time
    lexicon.add_pattern_with_purpose("ord_phrase_det_ord_noun", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // For the first time
    lexicon.add_pattern_with_purpose("ord_phrase_prep_det_ord_noun", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // The first of the month
    lexicon.add_pattern_with_purpose("ord_phrase_det_ord_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // His first novel
    lexicon.add_pattern_with_purpose("ord_phrase_poss_ord_noun_alt", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // =====================================================
    // ORDINAL NUMBERS IN SENTENCES
    // =====================================================
    
    // She was first
    lexicon.add_pattern_with_purpose("ord_sentence_pronoun_be_ord", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Ordinal)
    ], sentence_purpose.clone());
    
    // He came first
    lexicon.add_pattern_with_purpose("ord_sentence_pronoun_verb_ord", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Ordinal)
    ], sentence_purpose.clone());
    
    // This is the first time
    lexicon.add_pattern_with_purpose("ord_sentence_demo_be_det_ord_noun", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She finished second
    lexicon.add_pattern_with_purpose("ord_sentence_pronoun_verb_ord_alt", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Ordinal)
    ], sentence_purpose.clone());
    
    // The first person arrived
    lexicon.add_pattern_with_purpose("ord_sentence_det_ord_noun_verb", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // FRACTIONAL NUMBER PHRASES
    // =====================================================
    
    // Half of the cake
    lexicon.add_pattern_with_purpose("fraction_half_of_det_noun", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // One third of the population
    lexicon.add_pattern_with_purpose("fraction_one_third_of_det_noun", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // Two-thirds of the students
    lexicon.add_pattern_with_purpose("fraction_two_thirds_of_det_noun", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // Three-quarters of the work
    lexicon.add_pattern_with_purpose("fraction_three_quarters_of_det_noun", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // A quarter of the budget
    lexicon.add_pattern_with_purpose("fraction_det_quarter_of_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // Half the time
    lexicon.add_pattern_with_purpose("fraction_half_det_noun", vec![
        r(WordType::Number), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // =====================================================
    // FRACTIONS IN SENTENCES
    // =====================================================
    
    // Half of the cake is gone
    lexicon.add_pattern_with_purpose("fraction_sentence_subject_verb", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // One third of the students passed
    lexicon.add_pattern_with_purpose("fraction_sentence_plural_verb", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // She ate half the pizza
    lexicon.add_pattern_with_purpose("fraction_sentence_verb_fraction_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Number), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Two-thirds of the class agrees
    lexicon.add_pattern_with_purpose("fraction_sentence_singular_verb", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbSg)
    ], sentence_purpose.clone());
    
    // A third of the budget was spent
    lexicon.add_pattern_with_purpose("fraction_sentence_det_third_of_noun_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // PERCENTAGE PHRASES
    // =====================================================
    
    // Fifty percent of the population
    lexicon.add_pattern_with_purpose("percent_phrase_number_percent_of_det_noun", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // 10% of the budget
    lexicon.add_pattern_with_purpose("percent_phrase_symbol_of_det_noun", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // One hundred percent
    lexicon.add_pattern_with_purpose("percent_phrase_one_hundred_percent", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // Percentages in sentences
    lexicon.add_pattern_with_purpose("percent_sentence_subject_verb_adj", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // 75% of the work is complete
    lexicon.add_pattern_with_purpose("percent_sentence_number_symbol_of_noun_verb_adj", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // DECIMAL NUMBERS
    // =====================================================
    
    // 3.5
    lexicon.add_pattern_with_purpose("decimal_point_five", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // 3.14
    lexicon.add_pattern_with_purpose("decimal_two_digits", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Number), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // 0.5
    lexicon.add_pattern_with_purpose("decimal_zero_point_five", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // The number is 3.5
    lexicon.add_pattern_with_purpose("decimal_sentence_noun_be_number", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Number), r(WordType::NounSg), r(WordType::Number)
    ], sentence_purpose.clone());
    
    // Pi is approximately 3.14159
    lexicon.add_pattern_with_purpose("decimal_sentence_noun_be_approx_number", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Number), r(WordType::NounSg), r(WordType::Number), r(WordType::Number), r(WordType::Number), r(WordType::Number)
    ], sentence_purpose.clone());
    
    // =====================================================
    // RANGES OF NUMBERS
    // =====================================================
    
    // From 5 to 10
    lexicon.add_pattern_with_purpose("range_from_number_to_number", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // Between 5 and 10
    lexicon.add_pattern_with_purpose("range_between_number_and_number", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // Numbers 5-10
    lexicon.add_pattern_with_purpose("range_numbers_dash", vec![
        r(WordType::NounPl), r(WordType::Number), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // 5 to 10
    lexicon.add_pattern_with_purpose("range_number_to_number", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // The numbers range from 5 to 10
    lexicon.add_pattern_with_purpose("range_sentence_subject_range", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Number),
        r(WordType::Preposition), r(WordType::Number)
    ], sentence_purpose.clone());
    
    // Ages 18 to 65
    lexicon.add_pattern_with_purpose("range_noun_number_to_number", vec![
        r(WordType::NounPl), r(WordType::Number), r(WordType::Preposition), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // =====================================================
    // APPROXIMATE NUMBERS
    // =====================================================
    
    // About 50 people
    lexicon.add_pattern_with_purpose("approx_about_number_noun", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // Around 100 dollars
    lexicon.add_pattern_with_purpose("approx_around_number_noun", vec![
        r(WordType::Preposition), r(WordType::Number), r(WordType::NounPl)
    ], fragment_purpose.clone());
    
    // Approximately 200
    lexicon.add_pattern_with_purpose("approx_approximately_number", vec![
        r(WordType::Adverb), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // Nearly 500
    lexicon.add_pattern_with_purpose("approx_nearly_number", vec![
        r(WordType::Adverb), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // Roughly 1000
    lexicon.add_pattern_with_purpose("approx_roughly_number", vec![
        r(WordType::Adverb), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // Over 100
    lexicon.add_pattern_with_purpose("approx_over_number", vec![
        r(WordType::Preposition), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // Under 50
    lexicon.add_pattern_with_purpose("approx_under_number", vec![
        r(WordType::Preposition), r(WordType::Number)
    ], fragment_purpose.clone());
    
    // =====================================================
    // ARITHMETIC EXPRESSIONS IN SENTENCES
    // =====================================================
    
    // Two plus two equals four
    lexicon.add_pattern_with_purpose("math_addition_sentence", vec![
        r(WordType::Number), r(WordType::Conjunction), r(WordType::Number), r(WordType::VerbSg), r(WordType::Number)
    ], sentence_purpose.clone());
    
    // Five minus three is two
    lexicon.add_pattern_with_purpose("math_subtraction_sentence", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Number), r(WordType::VerbBe), r(WordType::Number)
    ], sentence_purpose.clone());
    
    // Ten times two equals twenty. "times" resolves NounPl (not NounSg); the
    // matcher's operator-noun exemption keeps it out of subject agreement.
    lexicon.add_pattern_with_purpose("math_multiplication_sentence", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Number), r(WordType::VerbSg), r(WordType::Number)
    ], sentence_purpose.clone());

    // Twenty divided by four is five
    lexicon.add_pattern_with_purpose("math_division_sentence", vec![
        r(WordType::Number), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Number), r(WordType::VerbBe), r(WordType::Number)
    ], sentence_purpose.clone());

    // 2 + 2 = 4 (spelled "two plus two equals four" — same NounPl operator shape)
    lexicon.add_pattern_with_purpose("math_symbolic_addition", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Number), r(WordType::VerbSg), r(WordType::Number)
    ], sentence_purpose.clone());
    
    // The sum of 5 and 3 is 8
    lexicon.add_pattern_with_purpose("math_sum_sentence", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Number), r(WordType::Conjunction), r(WordType::Number),
        r(WordType::VerbBe), r(WordType::Number)
    ], sentence_purpose);
}