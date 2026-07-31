// patterns/questions/wh_questions.rs - Complete WH- questions with all forms
// PRIORITY: 200 (higher than error patterns which are 100)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // WHAT QUESTIONS - Priority 200
    // =====================================================
    
    // What am I?
    lexicon.add_pattern_with_priority_and_purpose("q_what_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // What am I doing?
    lexicon.add_pattern_with_priority_and_purpose("q_what_am_i_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 200, PatternPurpose::Question);
    
    // What is he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_what_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // What is he/she/it doing?
    lexicon.add_pattern_with_priority_and_purpose("q_what_is_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)
    ], 200, PatternPurpose::Question);
    
    // What are you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_what_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // What are you/we/they doing?
    lexicon.add_pattern_with_priority_and_purpose("q_what_are_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 200, PatternPurpose::Question);
    
    // What is + noun (singular)
    lexicon.add_pattern_with_priority_and_purpose("q_what_is_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 200, PatternPurpose::Question);
    
    // What are + noun (plural)
    lexicon.add_pattern_with_priority_and_purpose("q_what_are_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)
    ], 200, PatternPurpose::Question);
    
    // What was I/he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_what_was_pronoun_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // What were you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_what_were_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // What did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_what_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // What did + noun + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_what_did_det_noun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // What does + he/she/it + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_what_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // What do + I/you/we/they + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_what_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHERE QUESTIONS - Priority 200
    // =====================================================
    
    // Where am I?
    lexicon.add_pattern_with_priority_and_purpose("q_where_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Where is he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_where_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // Where are you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_where_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Where was I/he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_where_was_pronoun_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Where were you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_where_were_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Where is + noun (singular)
    lexicon.add_pattern_with_priority_and_purpose("q_where_is_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 200, PatternPurpose::Question);
    
    // Where are + noun (plural)
    lexicon.add_pattern_with_priority_and_purpose("q_where_are_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)
    ], 200, PatternPurpose::Question);
    
    // Where do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_where_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Where does + he/she/it + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_where_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Where did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_where_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHEN QUESTIONS - Priority 200
    // =====================================================
    
    // When am I?
    lexicon.add_pattern_with_priority_and_purpose("q_when_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // When is he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_when_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // When are you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_when_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // When was I/he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_when_was_pronoun_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // When were you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_when_were_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // When do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_when_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // When does + he/she/it + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_when_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // When did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_when_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // When will + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_when_will_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHY QUESTIONS - Priority 200
    // =====================================================
    
    // Why am I?
    lexicon.add_pattern_with_priority_and_purpose("q_why_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Why is he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_why_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // Why are you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_why_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Why was I/he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_why_was_pronoun_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Why were you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_why_were_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Why do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_why_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Why does + he/she/it + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_why_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Why did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_why_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Why is + noun + verb-ing?
    lexicon.add_pattern_with_priority_and_purpose("q_why_is_noun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHO QUESTIONS - Priority 200
    // =====================================================
    
    // Who am I?
    lexicon.add_pattern_with_priority_and_purpose("q_who_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Who is he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_who_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // Who are you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_who_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Who was I/he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_who_was_pronoun_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Who were you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_who_were_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // Subject questions (who + verb without do-support)
    lexicon.add_pattern_with_priority_and_purpose("subj_q_who_verb_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], 200, PatternPurpose::Question);
    
    // Subject questions past tense
    lexicon.add_pattern_with_priority_and_purpose("subj_q_who_past_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast)
    ], 200, PatternPurpose::Question);
    
    // Who did + subject + verb? (object question)
    lexicon.add_pattern_with_priority_and_purpose("q_who_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Who does + he/she/it + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_who_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Who do + I/you/we/they + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_who_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Who is + verb-ing?
    lexicon.add_pattern_with_priority_and_purpose("q_who_is_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::VerbIng)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHOM QUESTIONS - Priority 200
    // =====================================================
    
    // Whom did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_whom_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Whom do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_whom_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Whom is + subject + verb-ing?
    lexicon.add_pattern_with_priority_and_purpose("q_whom_is_pronoun_ing", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHOSE QUESTIONS - Priority 200
    // =====================================================
    
    // Whose + noun + is + this/that?
    lexicon.add_pattern_with_priority_and_purpose("q_whose_noun_is_det", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Determiner)
    ], 200, PatternPurpose::Question);
    
    // Whose + noun + are + these/those?
    lexicon.add_pattern_with_priority_and_purpose("q_whose_noun_are_det", vec![
        r(WordType::QuestionWord), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Determiner)
    ], 200, PatternPurpose::Question);
    
    // Whose + noun + is + it?
    lexicon.add_pattern_with_priority_and_purpose("q_whose_noun_is_it", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // Whose + noun + did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_whose_noun_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // WHICH QUESTIONS - Priority 200
    // =====================================================
    
    // Which + noun + is + this/that?
    lexicon.add_pattern_with_priority_and_purpose("q_which_noun_is_det", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Determiner)
    ], 200, PatternPurpose::Question);
    
    // Which + noun + are + these/those?
    lexicon.add_pattern_with_priority_and_purpose("q_which_noun_are_det", vec![
        r(WordType::QuestionWord), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Determiner)
    ], 200, PatternPurpose::Question);
    
    // Which one is it?
    lexicon.add_pattern_with_priority_and_purpose("q_which_one_is_it", vec![
        r(WordType::QuestionWord), r(WordType::Number), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // Which + noun + do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_which_noun_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // Which + noun + did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_which_noun_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // =====================================================
    // HOW QUESTIONS - Priority 200
    // =====================================================
    
    // How am I?
    lexicon.add_pattern_with_priority_and_purpose("q_how_am_i", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // How is he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_how_is_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 200, PatternPurpose::Question);
    
    // How are you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_how_are_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // How was I/he/she/it?
    lexicon.add_pattern_with_priority_and_purpose("q_how_was_pronoun_sg", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // How were you/we/they?
    lexicon.add_pattern_with_priority_and_purpose("q_how_were_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 200, PatternPurpose::Question);
    
    // How + adjective + is + noun?
    lexicon.add_pattern_with_priority_and_purpose("q_how_adj_is_noun", vec![
        r(WordType::QuestionWord), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::NounSg)
    ], 200, PatternPurpose::Question);
    
    // How do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_how_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // How does + he/she/it + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_how_does_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // How did + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_how_did_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // How often do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_how_often_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // How many + noun + do + subject + verb?
    lexicon.add_pattern_with_priority_and_purpose("q_how_many_noun_do_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);
    
    // How much + noun + is + there?
    lexicon.add_pattern_with_priority_and_purpose("q_how_much_noun_is_there", vec![
        r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb)
    ], 200, PatternPurpose::Question);

    // =====================================================
    // GOING-TO FUTURE - Priority 200
    // "What are we going to do?", "Where is she going to stay?"
    // =====================================================

    lexicon.add_pattern_with_priority_and_purpose("q_wh_be_pronoun_going_to_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj),
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_wh_be_sg3_going_to_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3),
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);

    // "When are we going to see the doctor?"
    lexicon.add_pattern_with_priority_and_purpose("q_wh_be_pronoun_going_to_verb_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj),
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], 200, PatternPurpose::Question);

    // "What is the dog going to do?"
    lexicon.add_pattern_with_priority_and_purpose("q_wh_be_det_noun_going_to_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::VerbIng), r(WordType::Preposition),
        r(WordType::VerbPl)
    ], 200, PatternPurpose::Question);

    // =====================================================
    // Log-discovered gaps (2026-06-14): WH-questions with do-support or a modal
    // plus a TRAILING OBJECT ("Why did you do that?", "Why would you do that?"),
    // and PRESENT-PERFECT WH-questions, including negated ones ("What have you
    // done?", "Why have you done this?", "Why have you not done this?"). The
    // existing do-support patterns stopped at the verb with no object slot, and
    // there was no perfect-aspect family at all.
    // =====================================================
    {
        use WordType::*;
        let q = PatternPurpose::Question;
        let mut n = 0usize;
        let mut add = |lexicon: &mut Lexicon, tail: Vec<WordType>| {
            let mut full = vec![QuestionWord];
            full.extend(tail);
            let slots: Vec<_> = full.into_iter().map(r).collect();
            lexicon.add_pattern_with_priority_and_purpose(
                &format!("q_log0614_{:02}", n), slots, 200, q.clone());
            n += 1;
        };

        // Trailing direct-object realizations. "that"/"this" tag as PronounSubj,
        // object pronouns as PronounObj.
        let objects: [&[WordType]; 4] = [
            &[PronounSubj], &[PronounObj], &[Determiner, NounSg], &[Determiner, NounPl],
        ];

        // (1) do-support / modal + base verb + object. Aux paired with an
        // agreeing subject, mirroring the existing object-less patterns.
        let do_prefixes: [&[WordType]; 6] = [
            &[VerbPast, PronounSubj],  // did you
            &[VerbPast, PronounSg3],   // did he
            &[VerbPl, PronounSubj],    // do you
            &[VerbSg, PronounSg3],     // does he
            &[Auxiliary, PronounSubj], // would you / will you / can you
            &[Auxiliary, PronounSg3],  // would he
        ];
        for pre in do_prefixes.iter() {
            for obj in objects.iter() {
                let mut tail = pre.to_vec();
                tail.push(VerbPl);          // do (base verb)
                tail.extend_from_slice(obj);
                add(lexicon, tail);
            }
        }

        // (2) present perfect: have/has + subject + (not)? + past participle,
        // with an optional trailing object. "you" resolves to PronounSubj or
        // PronounObj depending on context, so both are covered.
        let perfect_prefixes: [&[WordType]; 3] = [
            &[VerbPl, PronounSubj],  // have you
            &[VerbPl, PronounObj],   // have you (alternate resolution)
            &[VerbSg, PronounSg3],   // has he
        ];
        for pre in perfect_prefixes.iter() {
            for neg in [false, true] {
                for obj_opt in 0..=objects.len() {
                    let mut tail = pre.to_vec();
                    if neg { tail.push(Adverb); } // not
                    tail.push(VerbPast);          // done (past participle)
                    if obj_opt > 0 {
                        tail.extend_from_slice(objects[obj_opt - 1]);
                    }
                    add(lexicon, tail);
                }
            }
        }
    }
}