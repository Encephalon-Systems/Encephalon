// patterns/passive.rs - Passive voice patterns (be + past participle)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Basic passive
    lexicon.add_pattern_slots("passive_sg3_is_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("passive_noun_sg_is_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("passive_noun_pl_are_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbPast), o(WordType::Adverb)
    ]);
    
    // Passive with "by" phrase
    lexicon.add_pattern_slots("passive_noun_sg_is_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("passive_noun_pl_are_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Past passive
    lexicon.add_pattern_slots("passive_past_sg3_was_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast)
    ]);
    lexicon.add_pattern_slots("passive_past_noun_sg_was_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Modal passive
    lexicon.add_pattern_slots("passive_modal_pronoun_aux_be_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::VerbPast)
    ]);
    
    // Passive questions
    lexicon.add_pattern_slots("q_passive_is_noun_pastpart", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbPast)
    ]);
    lexicon.add_pattern_slots("q_passive_are_noun_pl_pastpart", vec![
        r(WordType::VerbPl), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbPast)
    ]);
}