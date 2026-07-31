// patterns/passive_expanded.rs - Expanded passive voice patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // Passive with modal + be + past participle
    lexicon.add_pattern_with_purpose("passive_modal_be_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Passive with present perfect (has/have been + past participle)
    lexicon.add_pattern_with_purpose("passive_perfect_has_been_pastpart", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("passive_perfect_have_been_pastpart", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Passive with future perfect (will have been + past participle)
    lexicon.add_pattern_with_purpose("passive_future_perfect_will_have_been_pastpart", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Passive with gerund (being + past participle)
    lexicon.add_pattern_with_purpose("passive_gerund_being_pastpart", vec![
        r(WordType::VerbIng), r(WordType::VerbPast), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // Passive with infinitive (to be + past participle)
    lexicon.add_pattern_with_purpose("passive_infinitive_to_be_pastpart", vec![
        r(WordType::Preposition), r(WordType::VerbBe), r(WordType::VerbPast),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // Double passive (is said to be + past participle)
    lexicon.add_pattern_with_purpose("passive_double_is_said_to_be_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::VerbBe), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Passive question (is it + past participle?)
    lexicon.add_pattern_with_purpose("passive_question_is_it_pastpart", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::PronounObj)
    ], sentence.clone());
    
    // Passive negative (is not + past participle)
    lexicon.add_pattern_with_purpose("passive_negative_is_not_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbPast)
    ], sentence.clone());
}