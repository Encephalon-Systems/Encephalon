// patterns/preposition_stranding.rs - Preposition stranding patterns
// These are FRAGMENTS (echo question responses) and QUESTIONS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // SHORT PREPOSITION STRANDING (echo responses) - FRAGMENTS
    // =====================================================
    
    // (Removed: a [Preposition, PronounSubj] echo fragment ("With who?") is
    // unreachable — after a preposition "who"/"whom" tag QuestionWord (covered by
    // the prep_strand_for_what frame below), "it"/"you" tag PronounObj (covered
    // by prep_strand_to_whom), and a true nominative ("with they") is rejected by
    // the validator's preposition-object-case check.)

    lexicon.add_pattern_with_purpose("prep_strand_to_whom", vec![
        r(WordType::Preposition), r(WordType::PronounObj)
    ], PatternPurpose::ValidFragment);
    
    lexicon.add_pattern_with_purpose("prep_strand_for_what", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], PatternPurpose::ValidFragment);
    
    lexicon.add_pattern_with_purpose("prep_strand_in_where", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], PatternPurpose::ValidFragment);
    
    // =====================================================
    // FULL PREPOSITION STRANDING QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prep_strand_q_who_did_pronoun_verb_with", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), 
        r(WordType::VerbPl), r(WordType::Preposition)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("prep_strand_q_what_are_pronoun_looking_for", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbIng), r(WordType::Preposition)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("prep_strand_q_where_did_pronoun_come_from", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), 
        r(WordType::VerbPl), r(WordType::Preposition)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("prep_strand_q_who_do_pronoun_work_for", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbPl), r(WordType::Preposition)
    ], PatternPurpose::Question);
    
    lexicon.add_pattern_with_purpose("prep_strand_q_what_are_pronoun_talking_about", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbIng), r(WordType::Preposition)
    ], PatternPurpose::Question);
}