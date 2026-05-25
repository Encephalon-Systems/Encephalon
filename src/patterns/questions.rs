// patterns/questions.rs - Complete question patterns (expanded)

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // YES/NO QUESTIONS - BE VERBS
    // =====================================================
    
    // Am I...?
    lexicon.add_pattern_slots("q_am_i", vec![r(WordType::VerbBe), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_am_i_adj", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_am_i_noun", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_am_i_ing", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_am_i_prep", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Preposition), r(WordType::NounSg)]);
    
    // Is he/she/it...?
    lexicon.add_pattern_slots("q_is_sg3", vec![r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_is_sg3_adj", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_is_sg3_noun", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_is_sg3_ing", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_is_sg3_prep", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Preposition), r(WordType::NounSg)]);
    
    // Is noun...?
    lexicon.add_pattern_slots("q_is_noun_sg", vec![r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_is_det_noun_sg", vec![r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_is_det_adj_noun_sg", vec![r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_is_noun_sg_adj", vec![r(WordType::VerbBe), r(WordType::NounSg), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_is_noun_sg_prep", vec![r(WordType::VerbBe), r(WordType::NounSg), r(WordType::Preposition), r(WordType::NounSg)]);
    
    // Are you/we/they...?
    lexicon.add_pattern_slots("q_are_pronoun", vec![r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_are_pronoun_adj", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_are_pronoun_noun", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_are_pronoun_ing", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_are_pronoun_prep", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Preposition), r(WordType::NounSg)]);
    
    // Are plural nouns...?
    lexicon.add_pattern_slots("q_are_noun_pl", vec![r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_are_det_noun_pl", vec![r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_are_det_adj_noun_pl", vec![r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_are_noun_pl_adj", vec![r(WordType::VerbPl), r(WordType::NounPl), r(WordType::Adjective)]);
    
    // Was/Were (past tense)
    lexicon.add_pattern_slots("q_was_i", vec![r(WordType::VerbBe), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_was_i_adj", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_was_i_noun", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_was_i_ing", vec![r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_was_sg3", vec![r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_was_sg3_adj", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_was_sg3_noun", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_was_sg3_ing", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_was_noun_sg", vec![r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_was_det_noun_sg", vec![r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_were_pronoun", vec![r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_were_pronoun_adj", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_were_pronoun_ing", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("q_were_noun_pl", vec![r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_were_det_noun_pl", vec![r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)]);
    
    // =====================================================
    // YES/NO QUESTIONS - DO/DOES/DID
    // =====================================================
    
    // Do I/you/we/they...?
    lexicon.add_pattern_slots("q_do_pronoun", vec![r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_do_pronoun_verb", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_do_pronoun_verb_noun", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_do_pronoun_verb_pronoun", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)]);
    lexicon.add_pattern_slots("q_do_pronoun_verb_adj", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_do_pronoun_verb_prep", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    
    // Do plural nouns...?
    lexicon.add_pattern_slots("q_do_noun_pl", vec![r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_do_det_noun_pl", vec![r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_do_det_noun_pl_verb", vec![r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_do_det_adj_noun_pl_verb", vec![r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl)]);
    
    // Does he/she/it...?
    lexicon.add_pattern_slots("q_does_sg3", vec![r(WordType::VerbSg), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_does_sg3_verb", vec![r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_does_sg3_verb_noun", vec![r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_does_sg3_verb_pronoun", vec![r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::PronounObj)]);
    lexicon.add_pattern_slots("q_does_sg3_verb_adj", vec![r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_does_sg3_verb_prep", vec![r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    
    // Does singular noun...?
    lexicon.add_pattern_slots("q_does_noun_sg", vec![r(WordType::VerbSg), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_does_det_noun_sg", vec![r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_does_det_noun_sg_verb", vec![r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_does_det_adj_noun_sg_verb", vec![r(WordType::VerbSg), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // Did (past tense)
    lexicon.add_pattern_slots("q_did_pronoun", vec![r(WordType::VerbPast), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_did_sg3", vec![r(WordType::VerbPast), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_did_pronoun_verb", vec![r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_did_pronoun_verb_noun", vec![r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_did_pronoun_verb_pronoun", vec![r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)]);
    lexicon.add_pattern_slots("q_did_pronoun_verb_adj", vec![r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_did_pronoun_verb_prep", vec![r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_did_det_noun_sg", vec![r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_did_det_noun_sg_verb", vec![r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_did_det_noun_pl", vec![r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_did_det_noun_pl_verb", vec![r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    
    // =====================================================
    // YES/NO QUESTIONS - MODAL VERBS
    // =====================================================
    
    // Can
    lexicon.add_pattern_slots("q_can_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_can_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_can_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_can_pronoun_verb_prep", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_can_noun_sg_verb", vec![r(WordType::Auxiliary), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // Could
    lexicon.add_pattern_slots("q_could_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_could_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_could_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_could_noun_sg_verb", vec![r(WordType::Auxiliary), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // Will
    lexicon.add_pattern_slots("q_will_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_will_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_will_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_will_pronoun_verb_prep", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_will_noun_sg_verb", vec![r(WordType::Auxiliary), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // Would
    lexicon.add_pattern_slots("q_would_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_would_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_would_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    
    // Should
    lexicon.add_pattern_slots("q_should_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_should_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_should_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    
    // May
    lexicon.add_pattern_slots("q_may_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_may_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // Might
    lexicon.add_pattern_slots("q_might_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_might_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // Must
    lexicon.add_pattern_slots("q_must_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_must_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHAT
    // =====================================================
    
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
    
    // What + do/does/did
    lexicon.add_pattern_slots("q_what_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_do_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_do_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_does_sg3_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_does_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_did_noun_sg_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // What + modal
    lexicon.add_pattern_slots("q_what_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_will_pronoun_verb_noun", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_what_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_what_would_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHERE
    // =====================================================
    
    lexicon.add_pattern_slots("q_where_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_where_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_is_det_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_is_sg3", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("q_where_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_where_are_det_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_where_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_where_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_do_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_did_pronoun_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_where_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_where_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHEN
    // =====================================================
    
    lexicon.add_pattern_slots("q_when_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_when_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_when_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_when_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_when_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHY
    // =====================================================
    
    lexicon.add_pattern_slots("q_why_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_why_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_why_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_why_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_would_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_why_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHO
    // =====================================================
    
    lexicon.add_pattern_slots("q_who_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_who_is_noun", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_who_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_are_noun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("q_who_are_pronoun", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("q_who_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_who_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHOM
    // =====================================================
    
    lexicon.add_pattern_slots("q_whom_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_whom_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whom_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whom_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whom_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - WHOSE
    // =====================================================
    
    lexicon.add_pattern_slots("q_whose_noun_is", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_whose_noun_are", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_whose_is_this", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_is_that", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_are_these", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_are_those", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_whose_det_noun_is", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    
    // =====================================================
    // WH- QUESTIONS - WHICH
    // =====================================================
    
    lexicon.add_pattern_slots("q_which_noun_is", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_which_noun_are", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_which_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_one_is", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_which_ones_are", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_which_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // WH- QUESTIONS - HOW (expanded)
    // =====================================================
    
    lexicon.add_pattern_slots("q_how_is", vec![r(WordType::Determiner), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_are", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_adj", vec![r(WordType::Determiner), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("q_how_adj_is_noun", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_adj_are_noun", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::VerbPl), r(WordType::NounPl)]);
    
    // How far / How long / How often / How old
    lexicon.add_pattern_slots("q_how_far_is", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_far_is_noun", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("q_how_long_does", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("q_how_long_does_noun_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_long_will", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::Auxiliary)]);
    lexicon.add_pattern_slots("q_how_often_do", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_often_does", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("q_how_old_is", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_old_is_noun", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe), r(WordType::NounSg)]);
    
    // How much / How many
    lexicon.add_pattern_slots("q_how_many", vec![r(WordType::Determiner), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_how_many_noun_are", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_many_noun_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_much", vec![r(WordType::Determiner), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("q_how_much_noun_is", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("q_how_much_noun_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // How + do/does/did/will/can/should
    lexicon.add_pattern_slots("q_how_do_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_does_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_did_pronoun_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_did_sg3_verb", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_will_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_can_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("q_how_should_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // NEGATIVE QUESTIONS
    // =====================================================
    
    // Isn't/Aren't/Wasn't/Weren't
    lexicon.add_pattern_slots("neg_q_isnt_sg3", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_isnt_sg3_adj", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("neg_q_isnt_sg3_ing", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("neg_q_isnt_noun_sg", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_arent_pronoun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("neg_q_arent_pronoun_adj", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("neg_q_arent_pronoun_ing", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("neg_q_arent_noun_pl", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("neg_q_wasnt_sg3", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_wasnt_noun_sg", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_werent_pronoun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("neg_q_werent_noun_pl", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl)]);
    
    // Doesn't/Don't/Didn't
    lexicon.add_pattern_slots("neg_q_doesnt_sg3_verb", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_doesnt_sg3_verb_noun", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_doesnt_noun_sg_verb", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_dont_pronoun_verb", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_dont_pronoun_verb_noun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_dont_noun_pl_verb", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_didnt_pronoun_verb", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_didnt_pronoun_verb_noun", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_didnt_sg3_verb", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_didnt_noun_sg_verb", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // Can't/Won't/Shouldn't/Couldn't/Wouldn't
    lexicon.add_pattern_slots("neg_q_cant_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_cant_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_cant_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_wont_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_wont_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_shouldnt_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_shouldnt_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_couldnt_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_wouldnt_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // Negative WH- Questions
    lexicon.add_pattern_slots("neg_q_why_dont_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_doesnt_sg3_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_didnt_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_isnt_sg3", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_what_dont_pronoun_like", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition)]);
    
    // =====================================================
    // SUBJECT QUESTIONS (no inversion)
    // =====================================================
    
    lexicon.add_pattern_slots("subj_q_who_verb", vec![r(WordType::Determiner), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("subj_q_who_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_who_verb_prep", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_who_past_verb", vec![r(WordType::Determiner), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("subj_q_who_past_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_what_verb", vec![r(WordType::Determiner), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("subj_q_what_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_what_past_verb", vec![r(WordType::Determiner), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("subj_q_what_past_verb_noun", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("subj_q_which_noun_verb", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("subj_q_which_noun_past_verb", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("subj_q_which_noun_pl_verb", vec![r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("subj_q_which_verb", vec![r(WordType::Determiner), r(WordType::VerbSg)]);
    
    // =====================================================
    // ECHO QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("echo_q_pronoun_verb_what", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_past_what", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_went_where", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_said_what", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_did_what", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    
    // Perfect tense echo questions (You have been where?)
    lexicon.add_pattern_slots("echo_q_perfect_been_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("echo_q_perfect_sg3_been_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("echo_q_perfect_noun_sg_been_qword", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("echo_q_perfect_noun_pl_been_qword", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    
    // Perfect echo with other past participles (You have eaten what?)
    lexicon.add_pattern_slots("echo_q_perfect_pastpart_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("echo_q_perfect_sg3_pastpart_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    
    // =====================================================
    // HOW COME QUESTIONS (informal alternative to "why")
    // =====================================================
    
    lexicon.add_pattern_slots("q_how_come_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_how_come_sg3_verb", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_how_come_noun_sg_verb", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::NounSg), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_how_come_pronoun_past_verb", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // =====================================================
    // WHAT IF QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("q_what_if_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_what_if_noun_sg_verb", vec![
        r(WordType::Determiner), r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg)
    ]);
    lexicon.add_pattern_slots("q_what_if_pronoun_past_verb", vec![
        r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // =====================================================
    // WHAT ABOUT / HOW ABOUT (suggestions)
    // =====================================================
    
    lexicon.add_pattern_slots("q_what_about_noun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("q_what_about_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)
    ]);
    lexicon.add_pattern_slots("q_what_about_pronoun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)
    ]);
    lexicon.add_pattern_slots("q_what_about_ing", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::VerbIng)
    ]);
    lexicon.add_pattern_slots("q_how_about_noun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("q_how_about_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)
    ]);
    lexicon.add_pattern_slots("q_how_about_pronoun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)
    ]);
    lexicon.add_pattern_slots("q_how_about_ing", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // WHY DON'T SUGGESTIONS (expanded with object)
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_why_dont_pronoun_verb_noun", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("neg_q_why_dont_we_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // ISN'T IT THAT / IS IT THAT (rhetorical/emphatic)
    // =====================================================
    
    lexicon.add_pattern_slots("q_isnt_it_that_clause", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_is_it_that_clause", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // OR WHAT? TAG (emphatic)
    // =====================================================
    
    lexicon.add_pattern_slots("tag_or_what", vec![
        r(WordType::Conjunction), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("tag_or_what_question", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Conjunction), r(WordType::Determiner)
    ]);
    
    // =====================================================
    // HOW EVER / WHO EVER (emphatic questions)
    // =====================================================
    
    lexicon.add_pattern_slots("q_who_ever_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg)
    ]);
    lexicon.add_pattern_slots("q_who_ever_past_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast)
    ]);
    lexicon.add_pattern_slots("q_how_ever_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_how_ever_did_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_what_ever_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_where_ever_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // SO WHAT? / NOW WHAT? (short rhetorical)
    // =====================================================
    
    lexicon.add_pattern_slots("rhetorical_so_what", vec![
        r(WordType::Adverb), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("rhetorical_now_what", vec![
        r(WordType::Adverb), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("rhetorical_then_what", vec![
        r(WordType::Adverb), r(WordType::Determiner)
    ]);
    
    // =====================================================
    // HOW MANY TIMES / HOW LONG AGO
    // =====================================================
    
    lexicon.add_pattern_slots("q_how_many_times_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_how_many_times_has_sg3_pastpart", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounPl), 
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPast)
    ]);
    lexicon.add_pattern_slots("q_how_many_times_have_pronoun_pastpart", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounPl), 
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    lexicon.add_pattern_slots("q_how_long_ago_did_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb), 
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_how_long_ago_was", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbBe)
    ]);
    
    // =====================================================
    // COULD IT BE THAT... (speculative)
    // =====================================================
    
    lexicon.add_pattern_slots("q_could_it_be_that_clause", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbBe), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("q_could_it_be_that_noun_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbBe), 
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg)
    ]);
    
    // =====================================================
    // RHETORICAL QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("rhetorical_who_knows", vec![r(WordType::Determiner), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("rhetorical_who_cares", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("rhetorical_why_bother", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("rhetorical_who_doesnt", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::Adverb)]);
    lexicon.add_pattern_slots("rhetorical_whats_the_point", vec![r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)]);
    
    // =====================================================
    // CHOICE/ALTERNATIVE QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("choice_q_is_it_noun_or_noun", vec![r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("choice_q_are_you_noun_or_noun", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("choice_q_do_you_verb_or_verb", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("choice_q_does_sg3_verb_or_verb", vec![r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("choice_q_did_pronoun_verb_or_verb", vec![r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("choice_q_would_you_verb_or_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("choice_q_would_you_like_noun_or_noun", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("choice_q_should_i_verb_or_verb", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    
    // =====================================================
    // PREPOSITION STRANDING IN QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("prep_strand_q_who_did_pronoun_verb_with", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition)]);
    lexicon.add_pattern_slots("prep_strand_q_what_are_pronoun_looking_for", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng), r(WordType::Preposition)]);
    lexicon.add_pattern_slots("prep_strand_q_where_did_pronoun_come_from", vec![r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition)]);
    lexicon.add_pattern_slots("prep_strand_q_who_do_pronoun_work_for", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition)]);
    lexicon.add_pattern_slots("prep_strand_q_what_are_pronoun_talking_about", vec![r(WordType::Determiner), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng), r(WordType::Preposition)]);
    
    // Preposition stranding - short forms
    lexicon.add_pattern_slots("prep_strand_with_who", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("prep_strand_to_whom", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("prep_strand_for_what", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("prep_strand_in_where", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    
    // =====================================================
    // INDIRECT QUESTIONS (expanded)
    // =====================================================
    
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_where", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_when", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_why", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_if", vec![r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Conjunction)]);
    lexicon.add_pattern_slots("indirect_q_do_you_know_where", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_do_you_know_when", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_do_you_know_if", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)]);
    lexicon.add_pattern_slots("indirect_q_i_wonder_why", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_i_wonder_where", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("indirect_q_i_wonder_if", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)]);
    lexicon.add_pattern_slots("indirect_q_do_you_have_any_idea", vec![r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)]);
    
    // =====================================================
    // TAG QUESTIONS (expanded with perfect tenses)
    // =====================================================
    
    // Be tag questions
    lexicon.add_pattern_slots("tag_be_sg3_is", vec![r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("tag_be_sg3_isnt", vec![r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("tag_be_pronoun_are", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_be_pronoun_arent", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_be_i_am", vec![r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_be_i_arent", vec![r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("echo_q_pronoun_aux_been_qword", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPast), r(WordType::Determiner)]);
    
    // Do tag questions
    lexicon.add_pattern_slots("tag_do_pronoun_dont", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_does_sg3_doesnt", vec![r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("tag_did_pronoun_didnt", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_do_pronoun_do", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_does_sg3_does", vec![r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbSg), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("tag_did_pronoun_did", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::PronounSubj)]);
    
    // Perfect tense tag questions (have/has + past participle)
    lexicon.add_pattern_slots("tag_perfect_have_havent", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_perfect_has_hasnt", vec![r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("tag_perfect_have_have", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_perfect_has_has", vec![r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbSg), r(WordType::PronounSg3)]);
    
    // Modal tag questions
    lexicon.add_pattern_slots("tag_modal_can_cant", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_modal_will_wont", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_modal_can_can", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_modal_will_will", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_modal_should_shouldnt", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_modal_would_wouldnt", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("tag_modal_could_couldnt", vec![r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj)]);

    // =====================================================
    // WHAT ABOUT / HOW ABOUT with pronoun objects
    // =====================================================
    
    lexicon.add_pattern_slots("q_what_about_pronoun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)
    ]);

    lexicon.add_pattern_slots("q_how_about_pronoun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)
    ]);
    
    // =====================================================
    // HOW LONG AGO patterns
    // =====================================================
    
    lexicon.add_pattern_slots("q_how_long_ago", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb)
    ]);

    lexicon.add_pattern_slots("q_how_long_ago_did_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb), 
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);

    lexicon.add_pattern_slots("q_how_long_ago_was", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbBe)
    ]);
    
    // =====================================================
    // COULD IT BE THAT (complete clause version)
    // =====================================================
    
    lexicon.add_pattern_slots("q_could_it_be_that_pronoun_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);

    lexicon.add_pattern_slots("q_could_it_be_that_noun_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg)
    ]);
    
    // =====================================================
    // WHAT ABOUT fragment (already in fragments.rs, but adding for completeness)
    // =====================================================
    
    lexicon.add_pattern_slots("q_what_about_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)
    ]);

    lexicon.add_pattern_slots("q_what_about_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)
    ]);

    lexicon.add_pattern_slots("q_what_about_pronoun_subj", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounSubj)
    ]);

    lexicon.add_pattern_slots("q_how_about_pronoun_subj", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounSubj)
    ]);

}