// patterns/exclamative.rs - Wh-exclamative sentences.
// "What a beautiful day!", "What lovely flowers!", "How wonderful!",
// "How fast he runs!", "How tall she is!".
// Exclamatives front a "what"/"how" phrase; they are COMPLETE utterances.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Exclamatives front a "what"/"how" phrase, so the validator routes them
    // through the question matcher; register them under the Question purpose so
    // they are reachable there.
    let s = PatternPurpose::Question;
    use WordType::*;

    // =========================================================
    // WHAT + NOUN PHRASE
    // "What a beautiful day!", "What a day!", "What lovely flowers!"
    // =========================================================

    lexicon.add_pattern_with_purpose("excl_what_det_adj_noun", vec![
        r(QuestionWord), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_what_det_noun", vec![
        r(QuestionWord), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_what_adj_noun_pl", vec![
        r(QuestionWord), r(Adjective), r(NounPl),
    ], s.clone());

    // with a trailing subject + copula: "What a day it is!"
    lexicon.add_pattern_with_purpose("excl_what_det_adj_noun_subj_be", vec![
        r(QuestionWord), r(Determiner), r(Adjective), r(NounSg), r(PronounSubj), r(VerbBe),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_what_det_noun_subj_be", vec![
        r(QuestionWord), r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_what_adj_noun_pl_subj_be", vec![
        r(QuestionWord), r(Adjective), r(NounPl), r(PronounSubj), r(VerbBe),
    ], s.clone());

    // =========================================================
    // HOW + ADJECTIVE / ADVERB
    // "How wonderful!", "How quickly!", "How tall she is!", "How fast he runs!"
    // =========================================================

    lexicon.add_pattern_with_purpose("excl_how_adj", vec![
        r(QuestionWord), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_how_adv", vec![
        r(QuestionWord), r(Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_how_adj_subj_be", vec![
        r(QuestionWord), r(Adjective), r(PronounSubj), r(VerbBe),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_how_adv_subj_vsg", vec![
        r(QuestionWord), r(Adverb), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // "How fast he runs!" — degree words like "fast" tag as adjectives.
    lexicon.add_pattern_with_purpose("excl_how_adj_subj_vsg", vec![
        r(QuestionWord), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_how_adj_subj_vpl", vec![
        r(QuestionWord), r(Adjective), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("excl_how_adv_subj_vpl", vec![
        r(QuestionWord), r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // "How big the house is!"
    lexicon.add_pattern_with_purpose("excl_how_adj_det_noun_be", vec![
        r(QuestionWord), r(Adjective), r(Determiner), r(NounSg), r(VerbBe),
    ], s);
}
