// patterns/questions/alternative.rs - Choice/alternative questions

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // CHOICE/ALTERNATIVE QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("choice_q_is_it_noun_or_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::NounSg), 
        r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("choice_q_are_you_noun_or_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::NounSg), 
        r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("choice_q_do_you_verb_or_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("choice_q_does_sg3_verb_or_verb", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("choice_q_did_pronoun_verb_or_verb", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("choice_q_would_you_verb_or_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("choice_q_would_you_like_noun_or_noun", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("choice_q_should_i_verb_or_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Conjunction), r(WordType::VerbPl)
    ]);
}