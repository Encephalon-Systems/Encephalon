// patterns/ecm_raising.rs - Exceptional case-marking / subject-to-object raising:
// believe/consider/expect/want/know + NP-object + to-infinitive.
// "I believe him to be honest", "We expect them to win",
// "I want him to stay", "They consider her to be the best".
//
// Tagging notes: the raised object → PronounObj (or determiner+noun); "to" →
// Preposition; "to be" → Preposition + VerbBe. The matrix subject/verb keep their
// own agreement; the raised NP is the object, not a second subject. All are
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // matrix verb + PRONOUN object + to be + complement
    // "I believe him to be honest"
    // =========================================================
    lexicon.add_pattern_with_purpose("ecm_pl_pron_to_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_pl_pron_to_be_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(Preposition), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_base_pron_to_be_adj", vec![
        r(PronounSubj), r(VerbBase), r(PronounObj), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_past_pron_to_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_sg_pron_to_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(PronounObj), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // matrix verb + PRONOUN object + to + bare verb
    // "We expect them to win", "I want him to stay"
    // =========================================================
    lexicon.add_pattern_with_purpose("ecm_base_pron_to_verb", vec![
        r(PronounSubj), r(VerbBase), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_pl_pron_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_past_pron_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_sg_pron_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_base_pron_to_verb_obj", vec![
        r(PronounSubj), r(VerbBase), r(PronounObj), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_pl_pron_to_verb_obj", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // matrix verb + DETERMINER-NOUN object + to-infinitive
    // "I expect the team to win", "We want the plan to succeed"
    // =========================================================
    lexicon.add_pattern_with_purpose("ecm_base_det_noun_to_verb", vec![
        r(PronounSubj), r(VerbBase), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_pl_det_noun_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_past_det_noun_to_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // "consider/find + object + ADJECTIVE" (no "to be")
    // "I consider him honest", "We found them helpful"
    // =========================================================
    lexicon.add_pattern_with_purpose("ecm_pl_pron_adj", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ecm_past_pron_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Adjective),
    ], s);
}
