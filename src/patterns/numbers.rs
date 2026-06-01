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

    // =====================================================
    // FRACTION SENTENCES (complete sentences)
    // =====================================================
    
    // Half the class is present
    lexicon.add_pattern_with_purpose("num_fraction_sentence_half_noun_be", vec![
        r(WordType::Number), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // One third of the students are absent
    lexicon.add_pattern_with_purpose("num_fraction_sentence_one_third_of_pl", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // Two-thirds of the work is done
    lexicon.add_pattern_with_purpose("num_fraction_sentence_two_thirds_of_sg", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // A quarter of the population lives here
    lexicon.add_pattern_with_purpose("num_fraction_sentence_quarter_of_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    // Three-quarters of the class voted
    lexicon.add_pattern_with_purpose("num_fraction_sentence_three_quarters_of_pl", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // PERCENTAGE SENTENCES
    // =====================================================
    
    // 50% of the population is vaccinated
    lexicon.add_pattern_with_purpose("num_percent_sentence", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // Twenty percent of the students passed
    lexicon.add_pattern_with_purpose("num_percent_sentence_word", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // One hundred percent of the effort was worth it
    lexicon.add_pattern_with_purpose("num_percent_sentence_complex", vec![
        r(WordType::Number), r(WordType::Number), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::Adjective), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // RANGE SENTENCES
    // =====================================================
    
    // The temperature is between 20 and 30 degrees
    lexicon.add_pattern_with_purpose("num_range_sentence_between", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::Number),
        r(WordType::Conjunction), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Sentence);
    
    // Prices range from $10 to $50
    lexicon.add_pattern_with_purpose("num_range_sentence_from_to", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg), r(WordType::Number),
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Number)
    ], PatternPurpose::Sentence);
    
    // It costs between 5 and 10 dollars
    lexicon.add_pattern_with_purpose("num_range_sentence_costs", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::Number),
        r(WordType::Conjunction), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // NUMBER AGREEMENT SENTENCES (demonstrating singular/plural)
    // =====================================================
    
    // One cat sleeps
    lexicon.add_pattern_with_purpose("num_agreement_one_sg_noun_sg_verb", vec![
        r(WordType::Number), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Two cats sleep
    lexicon.add_pattern_with_purpose("num_agreement_two_pl_noun_pl_verb", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // Zero cats sleep here
    lexicon.add_pattern_with_purpose("num_agreement_zero_pl_noun_pl_verb", vec![
        r(WordType::Number), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    // A single cat remains
    lexicon.add_pattern_with_purpose("num_agreement_single_sg_noun_sg_verb", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Several cats are playing
    lexicon.add_pattern_with_purpose("num_agreement_several_pl_noun_pl_verb_ing", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    // Many people agree
    lexicon.add_pattern_with_purpose("num_agreement_many_pl_noun_pl_verb", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // Few students attended
    lexicon.add_pattern_with_purpose("num_agreement_few_pl_noun_past_verb", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // ORDINAL NUMBER SENTENCES (complete sentences)
    // =====================================================
    
    // She came in first place
    lexicon.add_pattern_with_purpose("num_ordinal_sentence_pronoun_verb_prep_ord_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Ordinal), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // He was the second person to arrive
    lexicon.add_pattern_with_purpose("num_ordinal_sentence_pronoun_be_det_ord_noun_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // This is my third attempt
    lexicon.add_pattern_with_purpose("num_ordinal_sentence_demo_be_poss_ord_noun", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // The first step is the hardest
    lexicon.add_pattern_with_purpose("num_ordinal_sentence_det_ord_noun_be_det_adj", vec![
        r(WordType::Determiner), r(WordType::Ordinal), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // She finished third in the race
    lexicon.add_pattern_with_purpose("num_ordinal_sentence_pronoun_verb_ord_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // SUBJECT + VERB + NUMBER + NOUN (e.g., "I have two cats.")
    // =====================================================

    // Pronoun + verb + number + plural noun  ("I have two cats.")
    lexicon.add_pattern_with_purpose("num_pro_verbpl_num_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Sentence);

    // Pronoun + verb + number + singular noun  ("I have one cat.")
    lexicon.add_pattern_with_purpose("num_pro_verbpl_num_noun_sg", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Number), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // Pronoun + past verb + number + plural noun  ("She ate three apples.")
    lexicon.add_pattern_with_purpose("num_pro_verbpast_num_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("num_sg3_verbpast_num_noun_pl", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Sentence);

    // Det + noun + verb + number + noun  ("The team has three players.")
    lexicon.add_pattern_with_purpose("num_det_noun_verbsg_num_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Number), r(WordType::NounPl)
    ], PatternPurpose::Sentence);

    // =====================================================
    // ORDINAL PREDICATE (e.g., "He is first in line.")
    // =====================================================

    // Pronoun + be + ordinal + prep + noun  ("He is first in line.")
    lexicon.add_pattern_with_purpose("num_pro_be_ord_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Ordinal),
        r(WordType::Preposition), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("num_sg3_be_ord_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Ordinal),
        r(WordType::Preposition), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // FRACTION IMPERATIVE (e.g., "Give me half of the pizza.")
    // =====================================================

    // Verb + obj + noun + of + det + noun  ("Give me half of the pizza.")
    lexicon.add_pattern_with_purpose("num_imp_verb_obj_noun_of_det_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("num_imp_verbbase_obj_noun_of_det_noun", vec![
        r(WordType::VerbBase), r(WordType::PronounObj),
        r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

}