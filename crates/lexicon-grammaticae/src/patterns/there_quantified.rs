// patterns/there_quantified.rs - Existential "there" clauses with quantifier and
// numeral noun phrases.
// "There are many people", "There is some milk", "There are three cats",
// "There are several books on the table", "There is a cat and a dog".
// "there" tags as a (place) adverb, mirroring the base existential module.
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // quantifier determiner + noun
    lexicon.add_pattern_with_purpose("thereq_be_det_noun_pl", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_det_noun_sg", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_det_adj_noun_pl", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(Adjective), r(NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_det_adj_noun_sg", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    // numeral noun phrases
    lexicon.add_pattern_with_purpose("thereq_be_num_noun_pl", vec![
        r(Adverb), r(VerbBe), r(Number), r(NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_num_adj_noun_pl", vec![
        r(Adverb), r(VerbBe), r(Number), r(Adjective), r(NounPl),
    ], s.clone());

    // with a trailing prepositional phrase
    lexicon.add_pattern_with_purpose("thereq_be_det_noun_pl_pp", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounPl),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_det_noun_sg_pp", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_num_noun_pl_pp", vec![
        r(Adverb), r(VerbBe), r(Number), r(NounPl),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // with a trailing adverb
    lexicon.add_pattern_with_purpose("thereq_be_det_noun_pl_adv", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounPl), r(Adverb),
    ], s.clone());

    // coordinated existential noun phrases
    lexicon.add_pattern_with_purpose("thereq_be_det_noun_and_det_noun", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg),
        r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_det_noun_pl_and_det_noun_pl", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounPl),
        r(Conjunction), r(Determiner), r(NounPl),
    ], s.clone());

    // modal existential with a quantifier: "There will be many guests"
    lexicon.add_pattern_with_purpose("thereq_aux_be_det_noun_pl", vec![
        r(Adverb), r(Auxiliary), r(VerbBe), r(Determiner), r(NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_aux_be_num_noun_pl", vec![
        r(Adverb), r(Auxiliary), r(VerbBe), r(Number), r(NounPl),
    ], s.clone());

    // adjectival quantifier ("enough"): "There is enough food"
    lexicon.add_pattern_with_purpose("thereq_be_adj_noun_sg", vec![
        r(Adverb), r(VerbBe), r(Adjective), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("thereq_be_adj_noun_pl", vec![
        r(Adverb), r(VerbBe), r(Adjective), r(NounPl),
    ], s);
}
