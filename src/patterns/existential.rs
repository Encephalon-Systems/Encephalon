// patterns/existential.rs - There is/are patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Basic existential
    lexicon.add_pattern_slots("existential_there_is_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("existential_there_are_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl)
    ]);
    
    // Existential with location
    lexicon.add_pattern_slots("existential_there_is_noun_prep_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Existential with progressive
    lexicon.add_pattern_slots("existential_there_is_noun_ing_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("existential_there_are_noun_ing_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Existential questions
    lexicon.add_pattern_slots("existential_q_is_there_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("existential_q_are_there_noun", vec![
        r(WordType::VerbPl), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl)
    ]);
    
    // Negative existential
    lexicon.add_pattern_slots("existential_there_is_not_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("existential_there_are_not_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl)
    ]);
}