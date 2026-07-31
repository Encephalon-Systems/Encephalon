// patterns/wish_preference.rs - Wishes, preferences, and volition
// "I wish I knew", "I would rather stay", "She prefers tea", "I'd love to help"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // WISH + CLAUSE: "I wish I knew", "She wishes he would call"
    // =========================================================

    lexicon.add_pattern_with_purpose("wish_subj_verb_subj_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("wish_sg3_verb_subj_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounSubj),
        r(WordType::VerbPast),
    ], s.clone());

    // "I wish I were taller" (subjunctive be + adjective)
    lexicon.add_pattern_with_purpose("wish_subj_verb_subj_were_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // "I wish he would stay" (wish + modal)
    lexicon.add_pattern_with_purpose("wish_subj_verb_subj_modal_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::Auxiliary), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // WOULD RATHER: "I would rather stay", "She'd rather not go"
    // =========================================================

    lexicon.add_pattern_with_purpose("pref_subj_modal_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pref_sg3_modal_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl),
    ], s.clone());

    // "I would rather stay home" (with object/adverb)
    lexicon.add_pattern_with_purpose("pref_subj_modal_adv_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::NounSg),
    ], s.clone());

    // "I would rather have tea" (rather + verb + object)
    lexicon.add_pattern_with_purpose("pref_subj_modal_adv_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // PREFER: "I prefer coffee", "She prefers to walk"
    // =========================================================

    lexicon.add_pattern_with_purpose("pref_subj_prefer_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pref_sg3_prefer_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pref_subj_prefer_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pref_sg3_prefer_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // "I prefer tea to coffee"
    lexicon.add_pattern_with_purpose("pref_subj_prefer_noun_to_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // WOULD LIKE / WOULD LOVE: "I would like to help", "She'd love a cup"
    // =========================================================

    lexicon.add_pattern_with_purpose("pref_modal_subj_like_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pref_modal_subj_like_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // HOPE / EXPECT: "I hope so", "I hope to see you", "We expect rain"
    // =========================================================

    lexicon.add_pattern_with_purpose("pref_subj_hope_to_verb_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pref_subj_expect_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
    ], s);
}
