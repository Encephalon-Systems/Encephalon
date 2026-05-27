// patterns/questions/echo.rs - Echo questions

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Basic echo questions
    lexicon.add_pattern_slots("echo_q_pronoun_verb_what", vec![r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_past_what", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_went_where", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_said_what", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("echo_q_pronoun_did_what", vec![r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner)]);
    
    // Perfect tense echo questions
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
    
    // Perfect echo with other past participles
    lexicon.add_pattern_slots("echo_q_perfect_pastpart_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    lexicon.add_pattern_slots("echo_q_perfect_sg3_pastpart_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Determiner)
    ]);
    
    // Echo question with question word at end (e.g., "You've been where?")
    lexicon.add_pattern_slots("echo_q_subj_have_been_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Adverb)
    ]);
    
    // Echo question with question word at end (past tense)
    lexicon.add_pattern_slots("echo_q_subj_past_verb_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb)
    ]);
    
    // Echo question with preposition + question word (e.g., "With who?")
    lexicon.add_pattern_slots("echo_q_prep_qword", vec![
        r(WordType::Preposition), r(WordType::PronounSubj)
    ]);
    
    // Also accept pronoun object for "whom"
    lexicon.add_pattern_slots("echo_q_prep_whom", vec![
        r(WordType::Preposition), r(WordType::PronounObj)
    ]);
    
    // =====================================================
    // ADDITIONAL ECHO PATTERNS TO REACH 670+
    // =====================================================
    
    // Echo question with modal (e.g., "You can go where?")
    lexicon.add_pattern_slots("echo_q_modal_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // Echo question with modal + be (e.g., "You should be where?")
    lexicon.add_pattern_slots("echo_q_modal_be_qword", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    
    // Echo question with present perfect progressive (e.g., "You have been waiting where?")
    lexicon.add_pattern_slots("echo_q_perfect_prog_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        r(WordType::VerbIng), r(WordType::Adverb)
    ]);
    
    // Echo question with passive (e.g., "It was made where?")
    lexicon.add_pattern_slots("echo_q_passive_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Adverb)
    ]);
    
    // Echo question with negative contraction (e.g., "You haven't been where?")
    lexicon.add_pattern_slots("echo_q_neg_have_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), 
        r(WordType::VerbPast), r(WordType::Adverb)
    ]);
}