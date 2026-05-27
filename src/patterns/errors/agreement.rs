// patterns/errors/agreement.rs - Subject-verb agreement errors (priority 95)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // PRONOUN-VERB AGREEMENT ERRORS (Priority 100)
    // =====================================================
        println!("   Loading agreement errors...");

    // "I are" → should be "I am"
    lexicon.add_pattern_with_priority("error_i_are", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 100);
    
    // "I is" → should be "I am"
    lexicon.add_pattern_with_priority("error_i_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    // "You is" → should be "You are"
    lexicon.add_pattern_with_priority("error_you_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    // "He are" → should be "He is"
    lexicon.add_pattern_with_priority("error_he_are", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    // "She are" → should be "She is"
    lexicon.add_pattern_with_priority("error_she_are", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    // "It are" → should be "It is"
    lexicon.add_pattern_with_priority("error_it_are", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    // "We is" → should be "We are"
    lexicon.add_pattern_with_priority("error_we_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    // "They is" → should be "They are"
    lexicon.add_pattern_with_priority("error_they_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    // =====================================================
    // GENERAL AGREEMENT ERRORS (Priority 95)
    // =====================================================
    
    // "She run fast" → should be "She runs fast"
    lexicon.add_pattern_with_priority("error_sg3_plural_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 95);
    
    // "He run fast" → should be "He runs fast"
    lexicon.add_pattern_with_priority("error_he_plural_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 95);
    
    // "They runs fast" → should be "They run fast"
    lexicon.add_pattern_with_priority("error_plural_singular_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg)
    ], 95);
    
    // "The cat run" → should be "The cat runs"
    lexicon.add_pattern_with_priority("error_noun_sg_plural_verb", vec![
        r(WordType::NounSg), r(WordType::VerbPl)
    ], 95);
    
    // "The cats runs" → should be "The cats run"
    lexicon.add_pattern_with_priority("error_noun_pl_singular_verb", vec![
        r(WordType::NounPl), r(WordType::VerbSg)
    ], 95);

    // "I are red" → should be "I am red"
    lexicon.add_pattern_with_priority("error_i_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], 100);

    // "I are a doctor" → should be "I am a doctor"
    lexicon.add_pattern_with_priority("error_i_are_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], 100);

lexicon.add_pattern_with_priority("error_i_are_anything", vec![
    r(WordType::PronounSubj), r(WordType::VerbPl)
], 100);
}