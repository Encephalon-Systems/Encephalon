// patterns/prepositional_verbs.rs - Verbs governing a fixed preposition
// "I depend on you", "She believes in herself", "We agreed on a plan"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + VERB + PREP + PRONOUN
    // "I depend on you", "She cares about them"
    // =========================================================

    lexicon.add_pattern_with_purpose("prepv_subj_verb_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_sg3_verb_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_subj_past_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_sg3_past_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // SUBJECT + VERB + PREP + DET + NOUN
    // "We agreed on a plan", "He looked at the picture"
    // =========================================================

    lexicon.add_pattern_with_purpose("prepv_subj_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_sg3_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_subj_past_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_sg3_past_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // With adjective: "She believes in hard work"
    lexicon.add_pattern_with_purpose("prepv_sg3_verb_prep_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // Bare plural noun: "We believe in miracles"
    lexicon.add_pattern_with_purpose("prepv_subj_verb_prep_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // NOUN-PHRASE SUBJECT
    // "The result depends on the weather"
    // =========================================================

    lexicon.add_pattern_with_purpose("prepv_det_noun_verb_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // PHRASAL-PREPOSITIONAL: verb + particle + prep + object
    // "I look forward to it", "She put up with him"
    // =========================================================

    lexicon.add_pattern_with_purpose("prepv_subj_verb_adv_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_sg3_verb_adv_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // VERB + OBJECT + PREP + OBJECT
    // "I thanked her for the gift", "They blamed him for the loss"
    // =========================================================

    lexicon.add_pattern_with_purpose("prepv_subj_past_pron_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_sg3_past_pron_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // "I reminded her of the meeting" (det+noun object + prep + det+noun)
    lexicon.add_pattern_with_purpose("prepv_subj_past_det_noun_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // MODAL PREPOSITIONAL VERB
    // "You can count on me", "We should focus on this"
    // =========================================================

    lexicon.add_pattern_with_purpose("prepv_modal_subj_verb_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prepv_modal_subj_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s);
}
