// patterns/questions/indirect.rs - Indirect questions

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // INDIRECT QUESTIONS WITH "COULD YOU TELL ME"
    // =====================================================
    
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_where", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::PronounObj), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_when", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::PronounObj), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_why", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::PronounObj), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_could_you_tell_me_if", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::PronounObj), r(WordType::Conjunction)
    ]);
    
    // =====================================================
    // INDIRECT QUESTIONS WITH "DO YOU KNOW"
    // =====================================================
    
    lexicon.add_pattern_slots("indirect_q_do_you_know_where", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_do_you_know_when", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_do_you_know_if", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ]);
    
    // =====================================================
    // INDIRECT QUESTIONS WITH "I WONDER"
    // =====================================================
    
    lexicon.add_pattern_slots("indirect_q_i_wonder_why", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_i_wonder_where", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner)
    ]);
    
    lexicon.add_pattern_slots("indirect_q_i_wonder_if", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ]);
    
    // =====================================================
    // INDIRECT QUESTIONS WITH "DO YOU HAVE ANY IDEA"
    // =====================================================
    
    lexicon.add_pattern_slots("indirect_q_do_you_have_any_idea", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg)
    ]);
}