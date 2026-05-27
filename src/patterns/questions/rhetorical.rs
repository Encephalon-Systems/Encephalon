// patterns/questions/rhetorical.rs - Rhetorical questions

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // RHETORICAL QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("rhetorical_who_knows", vec![r(WordType::Determiner), r(WordType::VerbSg)]);
    lexicon.add_pattern_slots("rhetorical_who_cares", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("rhetorical_why_bother", vec![r(WordType::Determiner), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("rhetorical_who_doesnt", vec![r(WordType::Determiner), r(WordType::VerbSg), r(WordType::Adverb)]);
    lexicon.add_pattern_slots("rhetorical_whats_the_point", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // SO WHAT? / NOW WHAT? (short rhetorical)
    // =====================================================
    
    lexicon.add_pattern_slots("rhetorical_so_what", vec![r(WordType::Adverb), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("rhetorical_now_what", vec![r(WordType::Adverb), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("rhetorical_then_what", vec![r(WordType::Adverb), r(WordType::Determiner)]);
}