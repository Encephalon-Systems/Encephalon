// patterns/copular.rs - All patterns MUST start with subject
// No adverb-first patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // ALL PATTERNS START WITH SUBJECT (NO ADVERB FIRST)
    // =====================================================
    
    // Pronoun + be + adjective
    lexicon.add_pattern_with_purpose("copula_i_am_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_you_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_he_is_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_she_is_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_it_is_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_we_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_they_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // DETERMINER + NOUN + BE + ADJECTIVE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("copula_det_noun_sg_is_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("copula_det_noun_pl_are_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // PROPER NOUN + BE + ADJECTIVE
    // =====================================================

    lexicon.add_pattern_with_purpose("copula_name_sg_is_adj", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);

    // =====================================================
    // EMPHATIC "ONE" AS INDEFINITE ARTICLE
    // "That is one ugly dog", "This is one big problem". "one" tags as a
    // Number; here it is the emphatic equivalent of "a/an" before adj + noun.
    // =====================================================

    lexicon.add_pattern_with_purpose("copula_subj_be_one_adj_noun_sg", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Number),
        r(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Any pattern with Adverb as first slot
    // =====================================================
}