// patterns/raising_verbs.rs - Subject-raising predicates: seem/appear/tend/happen/
// prove + to-infinitive (or + adjective for seem/appear).
// "He seems to know", "She appears tired", "They tend to agree",
// "He seems happy", "It appears to be broken", "She seems to like it".
//
// Tagging notes: seems/appears → VerbSg, tend → VerbBase/VerbPl, "to" → Preposition.
// The raised subject agrees with the matrix verb (first subject vs first finite
// verb). All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // SEEM/APPEAR + to-infinitive
    // "He seems to know", "They seem to agree"
    // =========================================================
    lexicon.add_pattern_with_purpose("rais_sg_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_to_verb_base", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_pl_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_base_to_verb", vec![
        r(PronounSubj), r(VerbBase), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_to_verb_obj", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_to_verb_pron", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbPl), r(PronounObj),
    ], s.clone());

    // =========================================================
    // SEEM/APPEAR + to be + complement
    // "It appears to be broken", "He seems to be happy"
    // =========================================================
    lexicon.add_pattern_with_purpose("rais_sg_to_be_pp", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBe), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_to_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_to_be_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_pl_to_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // SEEM/APPEAR + (bare) adjective/NP — copular-like raising
    // "She appears tired", "He seems happy", "They seem nice"
    // =========================================================
    lexicon.add_pattern_with_purpose("rais_sg_adj", vec![
        r(PronounSubj), r(VerbSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_adv_adj", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_pl_adj", vec![
        r(PronounSubj), r(VerbPl), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_sg_like_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // NP-subject raising: "The plan seems to work", "The students tend to agree"
    // =========================================================
    lexicon.add_pattern_with_purpose("rais_npsubj_sg_to_verb", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_npsubj_pl_to_verb", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rais_npsubj_sg_adj", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Adjective),
    ], s);
}
