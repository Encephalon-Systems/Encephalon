// patterns/errors/agreement.rs - Subject-verb agreement errors (Priority 100 - lower than questions)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // "I" AGREEMENT ERRORS (Priority 100 - LOWER than questions)
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_i_are", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_i_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_i_are_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_i_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_i_is_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_i_is_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_i_were", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 100);
    
    // =====================================================
    // "ARE I" QUESTION ERRORS (Priority 100)
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_are_i", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_are_i_adj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_are_i_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), o(WordType::Determiner), r(WordType::NounSg)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_are_i_ing", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 100);
    
    // =====================================================
    // "HE/SHE/IT" AGREEMENT ERRORS (Priority 100)
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_he_are", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_he_are_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Adjective)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_she_are", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_it_are", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_he_am", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_he_were", vec![
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 100);
    
    // =====================================================
    // "YOU" AGREEMENT ERRORS (Priority 100)
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_you_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_you_is_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_you_am", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_you_was", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_you_has", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg)
    ], 100);
    
    // =====================================================
    // "WE/THEY" AGREEMENT ERRORS (Priority 100)
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_we_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_they_is", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_we_am", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_they_am", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_we_was", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_they_was", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], 100);
    
    // =====================================================
    // SINGULAR NOUN + PLURAL VERB (The cat are) - Priority 100
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_noun_sg_are", vec![
        r(WordType::NounSg), r(WordType::VerbPl)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_det_noun_sg_are", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_noun_sg_were", vec![
        r(WordType::NounSg), r(WordType::VerbPl)
    ], 100);
    
    // =====================================================
    // PLURAL NOUN + SINGULAR VERB (The cats is) - Priority 100
    // =====================================================
    
    lexicon.add_pattern_with_priority("error_noun_pl_is", vec![
        r(WordType::NounPl), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_det_noun_pl_is", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbBe)
    ], 100);
    
    lexicon.add_pattern_with_priority("error_noun_pl_was", vec![
        r(WordType::NounPl), r(WordType::VerbBe)
    ], 100);
    
    // =====================================================
    // TAG PATTERN - FRAGMENT (not a complete sentence)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("tag_or_what", vec![
        r(WordType::Conjunction), r(WordType::Determiner)
    ], PatternPurpose::Fragment);
}