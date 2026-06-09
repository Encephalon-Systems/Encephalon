// patterns/spatial_motion.rs - Locative predicates and motion to/from places
// "The book is on the table", "She went to the store", "We came from London"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + BE + LOCATIVE PP
    // "The book is on the table", "He is at home"
    // =========================================================

    lexicon.add_pattern_with_purpose("loc_det_noun_be_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("loc_det_noun_pl_be_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("loc_sg3_be_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("loc_subj_be_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Preposition),
        r(WordType::NounSg),
    ], s.clone());

    // "The keys are right here" (be + adverb of place)
    lexicon.add_pattern_with_purpose("loc_det_noun_pl_be_adv", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbBe),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("loc_sg3_be_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // MOTION VERB + DIRECTIONAL PP
    // "She went to the store", "We came from London"
    // =========================================================

    lexicon.add_pattern_with_purpose("motion_sg3_past_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("motion_subj_past_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("motion_subj_pres_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("motion_sg3_pres_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // "He walked into the room" (motion + into + room)
    lexicon.add_pattern_with_purpose("motion_det_noun_past_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // "She walked home" (motion + adverb of place)
    lexicon.add_pattern_with_purpose("motion_sg3_past_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // MOTION FROM ... TO ...
    // "They drove from Paris to Rome"
    // =========================================================

    lexicon.add_pattern_with_purpose("motion_subj_past_prep_noun_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // LOCATIVE WITH PROGRESSIVE: "She is sitting in the chair"
    // =========================================================

    lexicon.add_pattern_with_purpose("loc_sg3_be_verbing_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("loc_subj_be_verbing_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // MOTION + OBJECT + DIRECTIONAL
    // "She put the book on the shelf"
    // =========================================================

    lexicon.add_pattern_with_purpose("motion_sg3_past_det_noun_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s);
}
