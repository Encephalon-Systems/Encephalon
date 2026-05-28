// patterns/questions/wh_questions.rs - Complete WH- questions with all forms

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // WHAT QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_is_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_are_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_do_pronoun_do", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_did_pronoun_do", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_what_be_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // WHERE QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_is_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    // WHERE AM I? - FIXED
    lexicon.add_pattern_with_priority_and_purpose("q_where_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_where_be_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_where_is_number", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Number)
    ], 180, PatternPurpose::Question);

// NOT: "Where eighty-five is?" - this should not match
    
    // =====================================================
    // WHEN QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_when_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_when_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_when_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_when_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_when_will_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // WHY QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_be_pronoun_adj", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_be_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_why_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // WHO QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_who_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_who_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_who_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // WHO ARE YOU? - FIXED
    lexicon.add_pattern_with_priority_and_purpose("q_who_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    // WHO AM I? - FIXED
    lexicon.add_pattern_with_priority_and_purpose("q_who_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("subj_q_who_verb_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("subj_q_who_past_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // WHOM QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_whom_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_whom_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // WHOSE QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_whose_noun_is", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_whose_noun_are", vec![
        r(WordType::QuestionWord), r(WordType::NounPl), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // WHICH QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_which_noun_is", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_which_noun_are", vec![
        r(WordType::QuestionWord), r(WordType::NounPl), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // HOW QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_with_priority_and_purpose("q_how_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_how_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // HOW AM I? - FIXED
    lexicon.add_pattern_with_priority_and_purpose("q_how_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_how_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_how_adj_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_how_often_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
}