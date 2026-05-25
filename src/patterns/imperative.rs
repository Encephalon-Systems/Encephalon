// patterns/imperative.rs - Command patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Basic imperative (verb only)
    lexicon.add_pattern_slots("imperative_verb", vec![r(WordType::VerbPl)]);
    
    // Imperative with object
    lexicon.add_pattern_slots("imperative_verb_noun", vec![
        r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Imperative with pronoun object
    lexicon.add_pattern_slots("imperative_verb_pronoun", vec![r(WordType::VerbPl), r(WordType::PronounObj)]);
    
    // Imperative with prepositional phrase
    lexicon.add_pattern_slots("imperative_verb_prep_noun", vec![
        r(WordType::VerbPl), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Negative imperative (Don't...)
    lexicon.add_pattern_slots("imperative_neg_dont_verb", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("imperative_neg_dont_verb_noun", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Let's imperative
    lexicon.add_pattern_slots("imperative_lets_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("imperative_lets_verb_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Please + imperative
    lexicon.add_pattern_slots("imperative_please_verb", vec![
        r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("imperative_please_verb_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
}