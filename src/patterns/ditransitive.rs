// patterns/ditransitive.rs - Double-object (ditransitive) constructions
// "She gave him a book", "I told her the truth", "We sent them a letter"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + VERB + INDIRECT OBJECT (pronoun) + DIRECT OBJECT
    // "She gave him a book"
    // =========================================================

    lexicon.add_pattern_with_purpose("ditrans_sg3_past_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_subj_past_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_sg3_present_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_subj_present_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // Plural direct object: "I gave them books"
    lexicon.add_pattern_with_purpose("ditrans_subj_past_pron_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_sg3_past_pron_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::NounPl),
    ], s.clone());

    // Adjective in direct object: "She told him a funny story"
    lexicon.add_pattern_with_purpose("ditrans_sg3_past_pron_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_subj_past_pron_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // NOUN-PHRASE SUBJECT VARIANTS
    // "The teacher gave the students homework"
    // =========================================================

    lexicon.add_pattern_with_purpose("ditrans_det_noun_past_det_noun_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_det_noun_past_pron_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::PronounObj), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // PREPOSITIONAL DATIVE: "She gave a book to him"
    // =========================================================

    lexicon.add_pattern_with_purpose("ditrans_prep_sg3_past_det_noun_to_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_prep_subj_past_det_noun_to_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_prep_sg3_past_det_noun_to_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_prep_subj_pres_noun_pl_to_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    // "I sent a letter to the office"
    lexicon.add_pattern_with_purpose("ditrans_prep_subj_past_det_noun_to_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // "FOR" DATIVE: "She bought him a gift" / "She bought a gift for him"
    // =========================================================

    lexicon.add_pattern_with_purpose("ditrans_for_sg3_past_det_noun_for_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_for_subj_past_det_noun_for_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // MODAL DITRANSITIVE: "I will give you the keys"
    // =========================================================

    lexicon.add_pattern_with_purpose("ditrans_modal_subj_verb_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_modal_sg3_verb_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_modal_subj_verb_pron_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // TWO PRONOUN OBJECTS (informal): "Give it to me" handled elsewhere;
    // "She showed it to them"
    // =========================================================

    lexicon.add_pattern_with_purpose("ditrans_sg3_past_pron_to_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("ditrans_subj_past_pron_to_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s);
}
