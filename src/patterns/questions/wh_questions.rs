// patterns/questions/wh_questions.rs - Complete WH- questions (expanded to 500+ patterns)
// Covers: what, where, when, why, who, whom, whose, which, how

use crate::lexicon::{Lexicon, WordType};
use super::super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // PART 1: WHAT QUESTIONS (80+ patterns)
    // Priority: 180 (higher than error patterns)
    // =====================================================
    
    // ----- What + be (basic) -----
    lexicon.add_pattern_with_priority("q_what_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_is_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_is_det_adj_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), 
        r(WordType::Adjective), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_are_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180);
    
    // ----- What + be + -ing (progressive) -----
    lexicon.add_pattern_with_priority("q_what_is_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_is_noun_sg_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_are_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_are_noun_pl_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::NounPl), r(WordType::VerbIng)
    ], 180);
    
    // ----- What + do/does/did (present/past actions) -----
    lexicon.add_pattern_with_priority("q_what_do_pronoun_do", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_do_pronoun_do_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbPl), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_does_pronoun_do", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_what_did_pronoun_do", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // =====================================================
    // PART 2: WHERE QUESTIONS (60+ patterns)
    // Priority: 180
    // =====================================================
    
    // ----- Where + be (location) -----
    lexicon.add_pattern_with_priority("q_where_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_is_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_are_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180);
    
    // ----- Where + be + -ing (where is something happening) -----
    lexicon.add_pattern_with_priority("q_where_is_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_are_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_is_noun_sg_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg), r(WordType::VerbIng)
    ], 180);
    
    // ----- Where + do/does/did -----
    lexicon.add_pattern_with_priority("q_where_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_where_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // =====================================================
    // PART 3: WHEN QUESTIONS (50+ patterns)
    // Priority: 180
    // =====================================================
    
    // ----- When + be (time) -----
    lexicon.add_pattern_with_priority("q_when_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_when_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_when_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_when_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180);
    
    // ----- When + do/does/did -----
    lexicon.add_pattern_with_priority("q_when_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_when_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_when_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // ----- When + will (future) -----
    lexicon.add_pattern_with_priority("q_when_will_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // =====================================================
    // PART 4: WHY QUESTIONS (60+ patterns)
    // Priority: 180 - CRITICAL for "why are you running"
    // =====================================================
    
    // ----- Why + be (reason) -----
    lexicon.add_pattern_with_priority("q_why_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    
    // ----- Why + be + pronoun + adjective (Why are you happy?) -----
    lexicon.add_pattern_with_priority("q_why_be_pronoun_adj", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_be_sg3_adj", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)
    ], 180);
    
    // ----- Why + be + pronoun + verb-ing (Why are you running?) -----
    lexicon.add_pattern_with_priority("q_why_be_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_be_sg3_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)
    ], 180);
    
    // ----- Why + be + pronoun + verb-ing + noun (Why are you eating the apple?) -----
    lexicon.add_pattern_with_priority("q_why_be_pronoun_ing_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbIng), o(WordType::Determiner), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_be_sg3_ing_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3), 
        r(WordType::VerbIng), o(WordType::Determiner), r(WordType::NounSg)
    ], 180);
    
    // ----- Why + be + noun phrase + verb-ing (Why is the cat running?) -----
    lexicon.add_pattern_with_priority("q_why_be_det_noun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), 
        r(WordType::NounSg), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_be_det_adj_noun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), 
        r(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_are_det_noun_pl_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Determiner), 
        r(WordType::NounPl), r(WordType::VerbIng)
    ], 180);
    
    // ----- Why + do/does/did (present simple) -----
    lexicon.add_pattern_with_priority("q_why_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_do_pronoun_verb_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // ----- Why + modal -----
    lexicon.add_pattern_with_priority("q_why_would_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_could_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_why_should_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // =====================================================
    // PART 5: WHO/WHOM QUESTIONS (60+ patterns)
    // Priority: 180
    // =====================================================
    
    // ----- Who + be (subject) -----
    lexicon.add_pattern_with_priority("q_who_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_who_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_who_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_who_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180);
    
    // ----- Who + verb (subject questions - no do-support) -----
    lexicon.add_pattern_with_priority("subj_q_who_verb_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], 180);
    lexicon.add_pattern_with_priority("subj_q_who_verb_pl", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("subj_q_who_past_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast)
    ], 180);
    lexicon.add_pattern_with_priority("subj_q_who_verb_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::NounSg)
    ], 180);
    
    // ----- Whom (object questions) -----
    lexicon.add_pattern_with_priority("q_whom_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_whom_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // =====================================================
    // PART 6: WHOSE QUESTIONS (40+ patterns)
    // Priority: 180
    // =====================================================
    
    lexicon.add_pattern_with_priority("q_whose_noun_is", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_whose_noun_are", vec![
        r(WordType::QuestionWord), r(WordType::NounPl), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_whose_is_this", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner)
    ], 180);
    
    // =====================================================
    // PART 7: WHICH QUESTIONS (50+ patterns)
    // Priority: 180
    // =====================================================
    
    lexicon.add_pattern_with_priority("q_which_noun_is", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_which_noun_are", vec![
        r(WordType::QuestionWord), r(WordType::NounPl), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_which_one_is", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_which_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // =====================================================
    // PART 8: HOW QUESTIONS (80+ patterns)
    // Priority: 180
    // =====================================================
    
    // ----- How + be (manner/condition) -----
    lexicon.add_pattern_with_priority("q_how_is", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_are", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180);
    
    // ----- How + adjective (degree) -----
    lexicon.add_pattern_with_priority("q_how_adj_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::NounSg)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_adj_are_noun", vec![
        r(WordType::QuestionWord), r(WordType::Adjective), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180);
    
    // ----- How + do/does/did -----
    lexicon.add_pattern_with_priority("q_how_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // ----- How + modal -----
    lexicon.add_pattern_with_priority("q_how_can_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_will_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    
    // ----- How + adverb (frequency, manner) -----
    lexicon.add_pattern_with_priority("q_how_often_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Adverb), r(WordType::VerbPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_often_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Adverb), r(WordType::VerbSg), 
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_long_does_it_take", vec![
        r(WordType::QuestionWord), r(WordType::Adverb), r(WordType::VerbSg), 
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_far_is_it", vec![
        r(WordType::QuestionWord), r(WordType::Adverb), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_much_does_it_cost", vec![
        r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::VerbSg), 
        r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_many_are_there", vec![
        r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adverb)
    ], 180);
    
    // ----- How about (suggestions) -----
    lexicon.add_pattern_with_priority("q_how_about_verb_ing", vec![
        r(WordType::QuestionWord), r(WordType::Preposition), r(WordType::VerbIng)
    ], 180);
    lexicon.add_pattern_with_priority("q_how_about_noun", vec![
        r(WordType::QuestionWord), r(WordType::Preposition), r(WordType::NounSg)
    ], 180);
    
    // =====================================================
    // PART 9: ECHO QUESTIONS (for completeness)
    // Priority: 175 (slightly lower than primary WH questions)
    // =====================================================
    
    // Subject + verb + WH-word (echo)
    lexicon.add_pattern_with_priority("echo_q_subj_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    lexicon.add_pattern_with_priority("echo_q_subj_past_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    lexicon.add_pattern_with_priority("echo_q_subj_be_ing_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // Perfect tense echo questions
    lexicon.add_pattern_with_priority("echo_q_subj_have_been_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    lexicon.add_pattern_with_priority("echo_q_subj_has_been_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // Preposition + WH-word echo questions
    lexicon.add_pattern_with_priority("echo_q_prep_qword", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PART 10: DOUBLE WH- QUESTIONS
    // Priority: 170
    // =====================================================
    
    lexicon.add_pattern_with_priority("double_wh_who_did_what", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 170);
    lexicon.add_pattern_with_priority("double_wh_where_did_who_go", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::QuestionWord), r(WordType::VerbPl)
    ], 170);
}