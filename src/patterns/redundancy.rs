// patterns/redundancy.rs - Redundancy and repetition patterns
// These are COMPLETE SENTENCES and FRAGMENTS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let fragment_purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // REPETITION FOR EMPHASIS (already covered)
    // Additional repetition patterns
    // =====================================================
    
    // again and again
    lexicon.add_pattern_with_purpose("redund_again_and_again", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment_purpose.clone());
    
    // over and over
    lexicon.add_pattern_with_purpose("redund_over_and_over", vec![
        r(WordType::Preposition), r(WordType::Conjunction), r(WordType::Preposition)
    ], fragment_purpose.clone());
    
    // more and more
    lexicon.add_pattern_with_purpose("redund_more_and_more", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment_purpose.clone());
    
    // less and less
    lexicon.add_pattern_with_purpose("redund_less_and_less", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment_purpose.clone());
    
    // =====================================================
    // TAUTOLOGICAL EXPRESSIONS
    // =====================================================
    
    // It is what it is
    lexicon.add_pattern_with_purpose("redund_it_is_what_it_is", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], sentence_purpose.clone());
    
    // Facts are facts
    lexicon.add_pattern_with_purpose("redund_facts_are_facts", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // Rules are rules
    lexicon.add_pattern_with_purpose("redund_rules_are_rules", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // Boys will be boys
    lexicon.add_pattern_with_purpose("redund_boys_will_be_boys", vec![
        r(WordType::NounPl), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // A deal is a deal
    lexicon.add_pattern_with_purpose("redund_deal_is_deal", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // PLEONASTIC EXPRESSIONS
    // =====================================================
    
    // free gift
    lexicon.add_pattern_with_purpose("redund_free_gift", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // end result
    lexicon.add_pattern_with_purpose("redund_end_result", vec![
        r(WordType::NounSg), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // past history
    lexicon.add_pattern_with_purpose("redund_past_history", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // advance warning
    lexicon.add_pattern_with_purpose("redund_advance_warning", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // added bonus
    lexicon.add_pattern_with_purpose("redund_added_bonus", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // =====================================================
    // REPETITIVE CONJUNCTIONS
    // =====================================================
    
    // and etc.
    lexicon.add_pattern_with_purpose("redund_and_etc", vec![
        r(WordType::Conjunction), r(WordType::NounSg)
    ], fragment_purpose);
}