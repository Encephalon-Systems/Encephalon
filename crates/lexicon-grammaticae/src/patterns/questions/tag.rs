// patterns/questions/tag.rs - Tag questions
// FIXED: All patterns now have PatternPurpose::Question

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // BE TAG QUESTIONS
    // =====================================================
    
    // These patterns intentionally have duplicate verbs (e.g., "is...isn't")
    // They are QUESTIONS, not declarative sentences
    
    lexicon.add_pattern_with_purpose("tag_be_sg3_is", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_be_sg3_isnt", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_be_pronoun_are", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_be_pronoun_arent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_be_i_am", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_be_i_arent", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    // =====================================================
    // DO TAG QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("tag_do_pronoun_dont", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_does_sg3_doesnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_did_pronoun_didnt", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_do_pronoun_do", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_does_sg3_does", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbSg), r(WordType::PronounSg3)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_did_pronoun_did", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    // =====================================================
    // PERFECT TENSE TAG QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("tag_perfect_have_havent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_perfect_has_hasnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_perfect_have_have", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_perfect_has_has", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbSg), r(WordType::PronounSg3)
    ], PatternPurpose::Question);
    
    // =====================================================
    // MODAL TAG QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("tag_modal_can_cant", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_modal_will_wont", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_modal_can_can", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_modal_will_will", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_modal_should_shouldnt", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_modal_would_wouldnt", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("tag_modal_could_couldnt", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)
    ], PatternPurpose::Question);
    
    // =====================================================
    // SPECIAL TAG FORMS
    // =====================================================
    
    // Or what? (emphatic tag) - This is a fragment
    lexicon.add_pattern_with_purpose("tag_or_what", vec![
        r(WordType::Conjunction), r(WordType::Determiner)
    ], PatternPurpose::ValidFragment);
    
    lexicon.add_pattern_with_purpose("tag_or_what_question", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Conjunction), r(WordType::Determiner)
    ], PatternPurpose::Question);
}