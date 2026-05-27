// patterns/errors/intransitive.rs - Intransitive verb errors (priority 90)

use crate::lexicon::{Lexicon, WordType};
use super::super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // "I laugh the coffee" → should be "I laugh at the coffee"
    lexicon.add_pattern_with_priority("error_intransitive_laugh_object", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 90);
    
    // "She sleeps the bed" → should be "She sleeps in the bed"
    lexicon.add_pattern_with_priority("error_intransitive_sleeps_object", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 90);
    
    // "He sits the chair" → should be "He sits on the chair"
    lexicon.add_pattern_with_priority("error_intransitive_sits_object", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 90);
    
    // "It is sleeping the apple" → should be "It is sleeping"
    lexicon.add_pattern_with_priority("error_progressive_intransitive_sleeping", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Determiner), r(WordType::NounSg)
    ], 90);
    
    // "She is dancing the tea" → should be "She is dancing"
    lexicon.add_pattern_with_priority("error_progressive_intransitive_dancing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Determiner), r(WordType::NounSg)
    ], 90);
    
    // "You stood the apple" → should be "You stood" (intransitive)
    lexicon.add_pattern_with_priority("error_stood_transitive", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), r(WordType::NounSg)
    ], 90);
}