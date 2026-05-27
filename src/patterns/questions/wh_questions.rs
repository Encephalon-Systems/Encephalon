// patterns/questions/wh_questions.rs - WH- questions (expanded to ~200 patterns)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // WHAT QUESTIONS (expanded)
    // =====================================================
    
    // Basic what + be
    lexicon.add_pattern_slots("q_what_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_what_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_is_det_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_is_that", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_what_is_sg3", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_what_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_what_are_det_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_what_am_i", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_what_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    
    // What + do/does/did (expanded)
    lexicon.add_pattern_slots("q_what_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_do_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_do_pronoun_verb_adj", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_what_do_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_do_pronoun_verb_adv", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)]);
    lexicon.add_pattern_slots("q_what_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_does_sg3_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_does_sg3_verb_adj", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_what_does_sg3_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_does_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_did_pronoun_verb_adj", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_what_did_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_noun_pl_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::NounPl), r(WordType::VerbPl)]);
    
    // What + modal (expanded)
    lexicon.add_pattern_slots("q_what_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_will_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_will_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_can_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_should_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_would_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_could_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_might_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // What + be + -ing (progressive)
    lexicon.add_pattern_slots("q_what_is_sg3_ing", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_what_is_noun_sg_ing", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_what_are_pronoun_ing", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_what_are_noun_pl_ing", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl), r(WordType::VerbIng)]);
    
    // What + about (suggestions)
    lexicon.add_pattern_slots("q_what_about_noun", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_about_noun_pl", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_what_about_pronoun", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)]);
    lexicon.add_pattern_slots("q_what_about_ing", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::VerbIng)]);
    
    // What + if (hypothetical)
    lexicon.add_pattern_slots("q_what_if_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_if_pronoun_past", vec![r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("q_what_if_noun_verb", vec![r(WordType::Determiner), r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("q_what_if_noun_pl_verb", vec![r(WordType::Determiner), r(WordType::Conjunction), r(WordType::NounPl), r(WordType::VerbPl)]);
    
    // =====================================================
    // WHERE QUESTIONS (expanded)
    // =====================================================
    
    // Basic where + be
    lexicon.add_pattern_slots("q_where_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_where_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_is_det_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_is_sg3", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_where_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_where_are_det_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_where_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    
    // Where + do/does/did
    lexicon.add_pattern_slots("q_where_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_do_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_do_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_does_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_did_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_did_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // Where + modal
    lexicon.add_pattern_slots("q_where_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_can_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_would_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // Where + be + -ing
    lexicon.add_pattern_slots("q_where_is_sg3_ing", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_where_are_pronoun_ing", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    
    // =====================================================
    // WHEN QUESTIONS (expanded)
    // =====================================================
    
    // Basic when + be
    lexicon.add_pattern_slots("q_when_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_when_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_when_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_when_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    
    // When + do/does/did
    lexicon.add_pattern_slots("q_when_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_do_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_when_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_does_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_did_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_when_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // When + modal
    lexicon.add_pattern_slots("q_when_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WHY QUESTIONS (expanded)
    // =====================================================
    
    // Basic why + be
    lexicon.add_pattern_slots("q_why_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_why_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_why_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_why_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    
    // Why + do/does/did
    lexicon.add_pattern_slots("q_why_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_do_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_why_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_does_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_did_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_why_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // Why + modal
    lexicon.add_pattern_slots("q_why_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_would_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WHO QUESTIONS (expanded)
    // =====================================================
    
    // Basic who + be
    lexicon.add_pattern_slots("q_who_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_who_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_who_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_who_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    
    // Who + do/does/did (subject questions - no inversion)
    lexicon.add_pattern_slots("subj_q_who_verb", vec![r(WordType::Determiner), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("subj_q_who_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_who_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_who_past_verb", vec![r(WordType::Determiner), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("subj_q_who_past_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::NounSg)]);
    
    // Who + modal
    lexicon.add_pattern_slots("q_who_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WHOM, WHOSE, WHICH (expanded)
    // =====================================================
    
    // Whom (object questions)
    lexicon.add_pattern_slots("q_whom_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_whom_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whom_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whom_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whom_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // Whose (possessive)
    lexicon.add_pattern_slots("q_whose_noun_is", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_whose_noun_are", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whose_is_this", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_is_that", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_are_these", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_are_those", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner)]);
    
    // Which (choice)
    lexicon.add_pattern_slots("q_which_noun_is", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_which_noun_are", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_which_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_one_is", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_which_ones_are", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // HOW QUESTIONS (expanded to 50+ patterns)
    // =====================================================
    
    // Basic how + be
    lexicon.add_pattern_slots("q_how_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_adj", vec![r(WordType::Determiner), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_how_adj_is_noun", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_adj_are_noun", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbPl), r(WordType::NounPl)]);
    
    // How + do/does/did
    lexicon.add_pattern_slots("q_how_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_do_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_do_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_does_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_did_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // How + modal
    lexicon.add_pattern_slots("q_how_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_can_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_will_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_would_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // How + adverb (degree)
    lexicon.add_pattern_slots("q_how_often_do", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_often_does", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("q_how_often_did", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("q_how_often_will", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::Auxiliary)]);
    lexicon.add_pattern_slots("q_how_long_does", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("q_how_long_did", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("q_how_long_will", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::Auxiliary)]);
    lexicon.add_pattern_slots("q_how_far_is", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_far_can", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::Auxiliary)]);
    lexicon.add_pattern_slots("q_how_old_is", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_much_is", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_much_does", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("q_how_many_are", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_many_do", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::VerbPl)]);
    
    // How + about (suggestions)
    lexicon.add_pattern_slots("q_how_about_noun", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_about_noun_pl", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_how_about_pronoun", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)]);
    lexicon.add_pattern_slots("q_how_about_ing", vec![r(WordType::Determiner), r(WordType::Preposition), r(WordType::VerbIng)]);
    
    // How come (informal why)
    lexicon.add_pattern_slots("q_how_come_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_come_pronoun_past", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("q_how_come_noun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounSg), r(WordType::VerbSg)]);
    
    // =====================================================
    // HOW + ADJECTIVE (comparative questions)
    // =====================================================
    
    lexicon.add_pattern_slots("q_how_big_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_tall_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_wide_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_deep_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_high_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_fast_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_slow_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_heavy_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_light_is", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe)]);
}