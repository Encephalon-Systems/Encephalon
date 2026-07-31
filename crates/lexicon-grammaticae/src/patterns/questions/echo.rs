// patterns/questions/echo.rs - Echo questions (expanded with perfect tenses and prepositions)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // BASIC ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You did what?
    lexicon.add_pattern_with_priority("echo_q_pronoun_verb_what", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)
    ], 175);
    
    // You went where?
    lexicon.add_pattern_with_priority("echo_q_pronoun_past_where", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)
    ], 175);
    
    // You said what?
    lexicon.add_pattern_with_priority("echo_q_pronoun_said_what", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)
    ], 175);
    
    // You did what? (past with did)
    lexicon.add_pattern_with_priority("echo_q_pronoun_did_what", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)
    ], 175);
    
    // =====================================================
    // SIMPLE PAST ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You went where?
    lexicon.add_pattern_with_priority("echo_q_past_subj_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // You saw who?
    lexicon.add_pattern_with_priority("echo_q_past_subj_verb_who", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // He went where?
    lexicon.add_pattern_with_priority("echo_q_past_sg3_verb_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // The cat went where?
    lexicon.add_pattern_with_priority("echo_q_past_noun_verb_qword", vec![
        r(WordType::NounSg), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PROGRESSIVE ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You are going where?
    lexicon.add_pattern_with_priority("echo_q_prog_subj_be_ing_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // He is sleeping where?
    lexicon.add_pattern_with_priority("echo_q_prog_sg3_be_ing_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // The cat is sleeping where?
    lexicon.add_pattern_with_priority("echo_q_prog_noun_be_ing_qword", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // They are eating what?
    lexicon.add_pattern_with_priority("echo_q_prog_pronoun_are_ing_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PERFECT TENSE ECHO QUESTIONS (Priority: 175)
    // Fixes: "You have been where?"
    // =====================================================
    
    // You have been where? (present perfect)
    lexicon.add_pattern_with_priority("echo_q_perfect_subj_have_been_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // He has gone where?
    lexicon.add_pattern_with_priority("echo_q_perfect_sg3_has_pastpart_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // You have eaten what?
    lexicon.add_pattern_with_priority("echo_q_perfect_subj_have_pastpart_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // She has seen who?
    lexicon.add_pattern_with_priority("echo_q_perfect_sg3_has_pastpart_who", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PERFECT PROGRESSIVE ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You have been doing what?
    lexicon.add_pattern_with_priority("echo_q_perfect_prog_subj_have_been_ing_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // He has been sleeping where?
    lexicon.add_pattern_with_priority("echo_q_perfect_prog_sg3_has_been_ing_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        r(WordType::VerbIng), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PAST PERFECT ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You had gone where?
    lexicon.add_pattern_with_priority("echo_q_past_perfect_subj_had_pastpart_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // He had seen who?
    lexicon.add_pattern_with_priority("echo_q_past_perfect_sg3_had_pastpart_who", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // MODAL ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You can go where?
    lexicon.add_pattern_with_priority("echo_q_modal_can_pronoun_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // You should go where?
    lexicon.add_pattern_with_priority("echo_q_modal_should_pronoun_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // You would eat what?
    lexicon.add_pattern_with_priority("echo_q_modal_would_pronoun_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // You could see who?
    lexicon.add_pattern_with_priority("echo_q_modal_could_pronoun_verb_who", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // You must go where?
    lexicon.add_pattern_with_priority("echo_q_modal_must_pronoun_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // MODAL + BE ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You should be where?
    lexicon.add_pattern_with_priority("echo_q_modal_be_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::QuestionWord)
    ], 175);
    
    // He would be who?
    lexicon.add_pattern_with_priority("echo_q_modal_be_who", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PASSIVE ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // It was made where?
    lexicon.add_pattern_with_priority("echo_q_passive_it_was_pastpart_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // The book was written by whom?
    lexicon.add_pattern_with_priority("echo_q_passive_noun_was_pastpart_prep_qword", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbPast), 
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // NEGATIVE ECHO QUESTIONS (Priority: 175)
    // =====================================================
    
    // You haven't been where?
    lexicon.add_pattern_with_priority("echo_q_neg_present_perfect_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), 
        r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);
    
    // You don't like what?
    lexicon.add_pattern_with_priority("echo_q_neg_present_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), 
        r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // He didn't go where?
    lexicon.add_pattern_with_priority("echo_q_neg_past_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), 
        r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PREPOSITION + WH- ECHO QUESTIONS (Priority: 180)
    // Fixes: "With who?", "To whom?", "From where?"
    // =====================================================
    
    // Generic: Preposition + QuestionWord (highest priority)
    lexicon.add_pattern_with_priority("echo_q_prep_qword", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // With who? (informal - "who" as pronoun subject)
    lexicon.add_pattern_with_priority("echo_q_prep_who", vec![
        r(WordType::Preposition), r(WordType::PronounSubj)
    ], 180);
    
    // With whom? (formal - "whom" as object pronoun)
    lexicon.add_pattern_with_priority("echo_q_prep_whom", vec![
        r(WordType::Preposition), r(WordType::PronounObj)
    ], 180);
    
    // With what?
    lexicon.add_pattern_with_priority("echo_q_prep_what", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // To whom?
    lexicon.add_pattern_with_priority("echo_q_prep_to_whom", vec![
        r(WordType::Preposition), r(WordType::PronounObj)
    ], 180);
    
    // To what?
    lexicon.add_pattern_with_priority("echo_q_prep_to_what", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // From where?
    lexicon.add_pattern_with_priority("echo_q_prep_from_where", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // From where? (fallback - where as adverb)
    lexicon.add_pattern_with_priority("echo_q_prep_from_where_adv", vec![
        r(WordType::Preposition), r(WordType::Adverb)
    ], 175);
    
    // For what?
    lexicon.add_pattern_with_priority("echo_q_prep_for_what", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // By whom?
    lexicon.add_pattern_with_priority("echo_q_prep_by_whom", vec![
        r(WordType::Preposition), r(WordType::PronounObj)
    ], 180);
    
    // About what?
    lexicon.add_pattern_with_priority("echo_q_prep_about_what", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // Of whom?
    lexicon.add_pattern_with_priority("echo_q_prep_of_whom", vec![
        r(WordType::Preposition), r(WordType::PronounObj)
    ], 180);
    
    // On what?
    lexicon.add_pattern_with_priority("echo_q_prep_on_what", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 180);
    
    // In where? (colloquial)
    lexicon.add_pattern_with_priority("echo_q_prep_in_where", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], 175);
    
    // =====================================================
    // PREPOSITION + WH- + VERB (longer echo questions)
    // Priority: 175
    // =====================================================
    
    // With who did you go?
    lexicon.add_pattern_with_priority("echo_q_prep_who_did_pronoun_verb", vec![
        r(WordType::Preposition), r(WordType::PronounSubj), r(WordType::VerbPast), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 175);
    
    // To whom did you speak?
    lexicon.add_pattern_with_priority("echo_q_prep_whom_did_pronoun_verb", vec![
        r(WordType::Preposition), r(WordType::PronounObj), r(WordType::VerbPast), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 175);
    
    // =====================================================
    // REDUCED ECHO QUESTIONS (Priority: 170)
    // =====================================================
    
    // Who? (standalone)
    lexicon.add_pattern_with_priority("echo_q_standalone_who", vec![
        r(WordType::QuestionWord)
    ], 170);
    
    // Where? (standalone)
    lexicon.add_pattern_with_priority("echo_q_standalone_where", vec![
        r(WordType::QuestionWord)
    ], 170);
    
    // When? (standalone)
    lexicon.add_pattern_with_priority("echo_q_standalone_when", vec![
        r(WordType::QuestionWord)
    ], 170);
    
    // Why? (standalone)
    lexicon.add_pattern_with_priority("echo_q_standalone_why", vec![
        r(WordType::QuestionWord)
    ], 170);
    
    // How? (standalone)
    lexicon.add_pattern_with_priority("echo_q_standalone_how", vec![
        r(WordType::QuestionWord)
    ], 170);
    
    // What? (standalone)
    lexicon.add_pattern_with_priority("echo_q_standalone_what", vec![
        r(WordType::QuestionWord)
    ], 170);
    
    // =====================================================
    // ECHO QUESTIONS WITH "THAT" (Priority: 165)
    // =====================================================
    
    // You said that who?
    lexicon.add_pattern_with_priority("echo_q_that_who", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::QuestionWord)
    ], 165);
    
    // He thinks that what?
    lexicon.add_pattern_with_priority("echo_q_that_what", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::QuestionWord)
    ], 165);
    
    // =====================================================
    // DOUBLE WH- ECHO QUESTIONS (Priority: 160)
    // =====================================================
    
    // He said what to whom?
    lexicon.add_pattern_with_priority("echo_q_double_what_to_whom", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::QuestionWord), 
        r(WordType::Preposition), r(WordType::PronounObj)
    ], 160);
    
    // You gave what to who?
    lexicon.add_pattern_with_priority("echo_q_double_what_to_who", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord), 
        r(WordType::Preposition), r(WordType::PronounSubj)
    ], 160);
    
    // =====================================================
    // CONTINUOUS/PROGRESSIVE PREPOSITION ECHO (Priority: 175)
    // =====================================================
    
    // Who are you talking to?
    lexicon.add_pattern_with_priority("echo_q_who_be_pronoun_verb_ing_prep", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbIng), r(WordType::Preposition)
    ], 175);
    
    // What are you looking at?
    lexicon.add_pattern_with_priority("echo_q_what_be_pronoun_verb_ing_prep", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), 
        r(WordType::VerbIng), r(WordType::Preposition)
    ], 175);
    
    // Where are you going to?
    lexicon.add_pattern_with_priority("echo_q_where_be_pronoun_verb_ing_prep", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::VerbIng), r(WordType::Preposition)
    ], 175);

    // =====================================================
    // ECHO WITH OBJECT PRONOUN + WH- (Priority: 175)
    // Ditransitive / object-complement echoes: the wh-word is the
    // second object or the complement, kept in situ.
    // =====================================================

    // You called him what? / You gave him what?
    lexicon.add_pattern_with_priority("echo_q_subj_past_obj_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::QuestionWord)
    ], 175);

    // He told her what?
    lexicon.add_pattern_with_priority("echo_q_sg3_past_obj_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::QuestionWord)
    ], 175);

    // You give them what? (present)
    lexicon.add_pattern_with_priority("echo_q_subj_pl_obj_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::QuestionWord)
    ], 175);

    // =====================================================
    // ECHO WITH WH-DETERMINER + NOUN (Priority: 175)
    // "whose"/"which" tag as QuestionWord and head a noun phrase that
    // stays in situ: "You saw whose dog?", "You took which book?"
    // =====================================================

    // You saw whose dog? / You took which book?
    lexicon.add_pattern_with_priority("echo_q_subj_past_qword_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord), r(WordType::NounSg)
    ], 175);

    // He drove which car?
    lexicon.add_pattern_with_priority("echo_q_sg3_past_qword_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::QuestionWord), r(WordType::NounSg)
    ], 175);

    // You want which book? (present)
    lexicon.add_pattern_with_priority("echo_q_subj_pl_qword_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::NounSg)
    ], 175);

    // He wants which book? (present 3sg)
    lexicon.add_pattern_with_priority("echo_q_sg3_sg_qword_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::QuestionWord), r(WordType::NounSg)
    ], 175);

    // =====================================================
    // PRESENT-TENSE BARE ECHO (Priority: 175)
    // "You like what?", "He wants what?"
    // =====================================================

    // You like what?
    lexicon.add_pattern_with_priority("echo_q_subj_pl_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord)
    ], 175);

    // He wants what?
    lexicon.add_pattern_with_priority("echo_q_sg3_sg_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::QuestionWord)
    ], 175);

    // The boys went where? (plural noun subject)
    lexicon.add_pattern_with_priority("echo_q_noun_pl_past_qword", vec![
        r(WordType::NounPl), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);

    // The boys went where? (determiner + plural noun subject)
    lexicon.add_pattern_with_priority("echo_q_det_noun_pl_past_qword", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);

    // The cat went where? (determiner + singular noun subject)
    lexicon.add_pattern_with_priority("echo_q_det_noun_sg_past_qword", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::QuestionWord)
    ], 175);

    // The man is who? (determiner + singular noun + copula + wh)
    lexicon.add_pattern_with_priority("echo_q_det_noun_sg_be_qword", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::QuestionWord)
    ], 175);

    // =====================================================
    // COPULAR ECHO (Priority: 175)
    // "It is what?", "He is how old?", "They are where?"
    // =====================================================

    // It is what? / It was who?
    lexicon.add_pattern_with_priority("echo_q_sg3_be_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::QuestionWord)
    ], 175);

    // They are where?
    lexicon.add_pattern_with_priority("echo_q_subj_be_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::QuestionWord)
    ], 175);

    // He is how old? (degree question + adjective in situ)
    lexicon.add_pattern_with_priority("echo_q_sg3_be_qword_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::QuestionWord), r(WordType::Adjective)
    ], 175);

    // They are how old?
    lexicon.add_pattern_with_priority("echo_q_subj_be_qword_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::QuestionWord), r(WordType::Adjective)
    ], 175);
}