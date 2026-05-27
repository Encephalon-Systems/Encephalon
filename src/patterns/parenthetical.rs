// patterns/parenthetical.rs - Parenthetical expression patterns

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Subject , parenthetical , verb (e.g., "John, I think, is coming")
    lexicon.add_pattern_slots("parenthetical_subj_adv_verb", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbBe)
    ]);
    
    // Subject , adverb , verb (e.g., "The weather, however, is nice")
    lexicon.add_pattern_slots("parenthetical_subj_adv_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb), r(WordType::VerbBe)
    ]);
    
    // Subject , modal adverb , verb
    lexicon.add_pattern_slots("parenthetical_subj_modal_adv_verb", vec![
        r(WordType::NounSg), r(WordType::Adverb), r(WordType::VerbSg)
    ]);
    
    // Subject , phrase , verb
    lexicon.add_pattern_slots("parenthetical_subj_phrase_verb", vec![
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj), r(WordType::VerbSg)
    ]);
    
    // Beginning parenthetical (e.g., "Honestly, I don't know")
    lexicon.add_pattern_slots("parenthetical_initial_adv", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl)
    ]);
    
    // Beginning parenthetical with "to be honest"
    lexicon.add_pattern_slots("parenthetical_initial_phrase", vec![
        r(WordType::Preposition), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // End parenthetical (e.g., "It's nice, I suppose")
    lexicon.add_pattern_slots("parenthetical_final_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // However as parenthetical
    lexicon.add_pattern_slots("parenthetical_however", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
}