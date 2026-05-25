// patterns/comparative.rs - Comparative and superlative patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Comparative: Subject + be + adjective + than + noun
    lexicon.add_pattern_slots("comparative_noun_sg_is_adj_than_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("comparative_pronoun_are_adj_than_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounObj)
    ]);
    lexicon.add_pattern_slots("comparative_pronoun_is_adj_than_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Comparative with verb (runs faster than)
    lexicon.add_pattern_slots("comparative_noun_verb_adv_than_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Adverb), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Superlative: Subject + be + the + adjective + of/in
    lexicon.add_pattern_slots("superlative_noun_sg_is_det_adj_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("superlative_pronoun_is_det_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective)
    ]);
    
    // Equative (as...as)
    lexicon.add_pattern_slots("equative_noun_sg_is_as_adj_as_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("equative_pronoun_are_as_adj_as_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::PronounObj)
    ]);
}