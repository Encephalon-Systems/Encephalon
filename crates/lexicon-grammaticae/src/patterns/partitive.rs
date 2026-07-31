// patterns/partitive.rs - Partitive and quantifier-of constructions
// "Some of the students passed", "Most of them agree", "A lot of people came"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // QUANTIFIER + OF + DET + NOUN + VERB
    // "Some of the students passed", "Many of the books are old"
    // (quantifier word = Determiner)
    // =========================================================

    lexicon.add_pattern_with_purpose("part_det_of_det_noun_pl_verbpast", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_det_of_det_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // QUANTIFIER + OF + PRONOUN + VERB
    // "Most of them agree", "Some of us left", "None of it matters"
    // =========================================================

    lexicon.add_pattern_with_purpose("part_det_of_pron_verb", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_det_of_pron_verbpast", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::VerbPast),
    ], s.clone());

    // Quantifiers that tag as nouns ("most", "none", "all", "half"):
    // "Most of them agree", "None of us left". VerbBase slot: the notional-plural
    // quantifier head is tagged NounSg, so a VerbPl slot would fail SV agreement.
    lexicon.add_pattern_with_purpose("part_nounq_of_pron_verb", vec![
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::VerbBase),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_nounq_of_pron_verbpast", vec![
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_det_of_pron_be_adj", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // NUMBER + OF + DET + NOUN
    // "Two of the boys won", "Three of them stayed"
    // =========================================================

    lexicon.add_pattern_with_purpose("part_num_of_det_noun_pl_verbpast", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_num_of_pron_verbpast", vec![
        r(WordType::Number), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // "A LOT OF / PLENTY OF" + NOUN + VERB
    // "A lot of people came", "Plenty of food was left"
    // (a = Determiner, lot = NounSg, of = Preposition)
    // =========================================================

    lexicon.add_pattern_with_purpose("part_det_noun_of_noun_pl_verbpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::NounPl), r(WordType::VerbPast),
    ], s.clone());

    // Irregular plurals that tag NounSg ("people", "police"):
    // "A lot of people came".
    lexicon.add_pattern_with_purpose("part_det_noun_of_noun_sg_verbpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::NounSg), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_det_noun_of_noun_sg_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // PARTITIVE OBJECT: "I ate some of the cake", "She read most of it"
    // =========================================================

    lexicon.add_pattern_with_purpose("part_subj_verbpast_det_of_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("part_sg3_verbpast_det_of_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // MEASURE PARTITIVE: "a cup of coffee", "a piece of cake" as subject
    // "A glass of water is enough"
    // =========================================================

    lexicon.add_pattern_with_purpose("part_det_noun_of_noun_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // "I drank a cup of coffee" (measure partitive object)
    lexicon.add_pattern_with_purpose("part_subj_verbpast_det_noun_of_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::NounSg),
    ], s);
}
