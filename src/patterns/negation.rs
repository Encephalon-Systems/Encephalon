// patterns/negation.rs - Negation patterns (not, n't contractions)
// FIXED: All patterns have PatternPurpose::Negative

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // NEGATION COPULAR (be + not) - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_copula_i_am_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_i_am_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_sg3_is_not", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_sg3_is_not_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_pronoun_are_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_pronoun_are_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // NEGATION SIMPLE PRESENT (do/does not)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_present_pronoun_do_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_present_pronoun_do_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_present_sg3_does_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // NEGATION PAST (did not)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);

    // with pronoun object ("She did not call him.")
    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_verb_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Negative);

    // with sg3 subject ("He did not call him.")
    lexicon.add_pattern_with_purpose("neg_past_sg3_did_not_verb_obj", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // CONTRACTIONS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_cont_dont_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_cont_doesnt_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_cont_cant_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_cont_wont_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // NEGATION PROGRESSIVE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_prog_i_am_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_prog_pronoun_are_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbIng)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // REMOVED: Incomplete negation patterns (fragments)
    // =====================================================
}