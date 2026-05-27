// patterns/questions/yes_no.rs - Yes/No questions

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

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
}