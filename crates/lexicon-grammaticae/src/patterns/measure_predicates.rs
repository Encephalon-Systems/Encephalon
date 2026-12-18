// patterns/measure_predicates.rs - Age, price, and dimension predications
// "She is ten years old", "It costs five dollars", "The room is three meters wide"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // AGE: "She is ten years old", "He is twenty"
    // =========================================================

    lexicon.add_pattern_with_purpose("meas_sg3_be_num_noun_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Number),
        r(WordType::NounPl), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_sg3_be_num", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Number),
    ], s.clone());

    // "Sofia is seven.", "My granddaughter is seven.", "The boys are ten."
    // Only the pronoun subject had a frame; a name rejected and a noun
    // phrase rode `trailing_adjunct`. The agreement walk judges is/are.
    lexicon.add_pattern_with_purpose("meas_np_be_num", vec![
        Slot::sub(Category::NounPhrase), r(WordType::VerbBe), r(WordType::Number),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_det_noun_be_num_noun_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Number), r(WordType::NounPl), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // PRICE/COST: "It costs five dollars", "The book costs ten pounds"
    // =========================================================

    lexicon.add_pattern_with_purpose("meas_sg3_cost_num_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Number),
        r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_det_noun_cost_num_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Number), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_subj_paid_num_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Number),
        r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // DIMENSION: "The room is three meters wide", "It is two miles long"
    // =========================================================

    lexicon.add_pattern_with_purpose("meas_sg3_be_num_noun_adj_dim", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Number),
        r(WordType::NounPl), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_det_noun_be_num_noun_pl_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Number), r(WordType::NounPl), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // WEIGHT/MEASURE VERB: "It weighs ten kilos", "It measures two meters"
    // =========================================================

    lexicon.add_pattern_with_purpose("meas_sg3_weigh_num_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Number),
        r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // DURATION: "It lasted three hours", "The meeting took two days"
    // =========================================================

    lexicon.add_pattern_with_purpose("meas_sg3_last_num_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Number),
        r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_det_noun_took_num_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Number), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // ORDINAL PREDICATION: "She came first", "He finished second"
    // =========================================================

    lexicon.add_pattern_with_purpose("meas_sg3_verbpast_ordinal", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Ordinal),
    ], s.clone());

    lexicon.add_pattern_with_purpose("meas_subj_verbpast_ordinal", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Ordinal),
    ], s.clone());

    // "It is the first time" (ordinal in NP predicate)
    lexicon.add_pattern_with_purpose("meas_sg3_be_det_ordinal_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::Ordinal), r(WordType::NounSg),
    ], s);
}
