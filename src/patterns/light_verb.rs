// patterns/light_verb.rs - Light-verb / support-verb constructions
// "I take a shower", "She made a decision", "We had a meeting", "He gave a speech"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + LIGHT VERB + DET + NOUN
    // "I take a shower", "She makes a decision"
    // =========================================================

    lexicon.add_pattern_with_purpose("light_subj_pres_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_sg3_pres_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_subj_past_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_sg3_past_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // With adjective: "She made a quick decision"
    lexicon.add_pattern_with_purpose("light_subj_past_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_sg3_past_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // LIGHT VERB + NOUN + PREP PHRASE
    // "We had a look at the report", "She took a interest in music"
    // =========================================================

    lexicon.add_pattern_with_purpose("light_subj_past_det_noun_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_sg3_past_det_noun_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // NOUN-PHRASE SUBJECT
    // "The manager made a decision"
    // =========================================================

    lexicon.add_pattern_with_purpose("light_det_noun_past_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_det_noun_pres_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // MODAL LIGHT VERB
    // "I will take a break", "She should make an effort"
    // =========================================================

    lexicon.add_pattern_with_purpose("light_modal_subj_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_modal_sg3_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // "HAVE" POSSESSIVE-LIGHT: "I have an idea", "We have a problem"
    // =========================================================

    lexicon.add_pattern_with_purpose("light_have_subj_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_have_subj_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // PROGRESSIVE LIGHT VERB: "I am having a meeting"
    // =========================================================

    lexicon.add_pattern_with_purpose("light_prog_subj_be_verbing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("light_prog_sg3_be_verbing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s);
}
