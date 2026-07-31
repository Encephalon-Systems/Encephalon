// patterns/embedded_questions.rs - Indirect / embedded questions inside a
// declarative matrix clause.
// "I wonder where she is", "She knows why he left", "I asked if she was ready",
// "I know how to swim", "Tell me what you want".
// These are COMPLETE DECLARATIVE SENTENCES (the embedded clause keeps statement
// word order: wh-word + subject + verb, not subject-auxiliary inversion).

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // WH-CLAUSE: matrix verb + question word + subject + verb
    // "I wonder where she is", "She knows what he wants"
    // =========================================================

    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_subj_be", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbBe),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_subj_be", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbBe),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_subj_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_subj_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_subj_vpast", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_subj_vpast", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_wh_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // matrix verb + wh + subject + modal + base verb
    // "I wonder what they will do", "She knows what he can do"
    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_subj_modal_verb", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_subj_modal_verb", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_wh_subj_modal_verb", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    // embedded clause with its own object: "I know what he bought."
    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_subj_vpast_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbPast),
        r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_subj_vsg_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbSg),
        r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // IF / WHETHER CLAUSE (yes-no embedded question)
    // "I wonder if she is ready", "She asked whether he left"
    // =========================================================

    lexicon.add_pattern_with_purpose("embq_subj_vpl_if_subj_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_if_subj_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_if_subj_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpl_if_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_if_subj_vpast", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpl_if_subj_modal_verb", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    // Embedded clause with a "be + past participle" predicate (passive /
    // resultative): "I know if I am done", "She wonders whether it is finished".
    // "I am done" is itself a valid clause, so it is valid embedded too.
    lexicon.add_pattern_with_purpose("embq_subj_vpl_if_subj_be_vpast", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_if_subj_be_vpast", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_if_subj_be_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbPast),
    ], s.clone());

    // Embedded progressive predicate: "I wonder if she is coming".
    lexicon.add_pattern_with_purpose("embq_subj_vpl_if_subj_be_ving", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_if_subj_be_ving", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbIng),
    ], s.clone());

    // Embedded modal + be + past participle (future passive):
    // "I know if I will be done", "She asks whether it can be fixed".
    lexicon.add_pattern_with_purpose("embq_subj_vpl_if_subj_modal_be_vpast", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBe), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_if_subj_modal_be_vpast", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBe), r(VerbPast),
    ], s.clone());

    // Matrix verb carrying its own modal: "I will know if I am done",
    // "I will know if I will be done".
    lexicon.add_pattern_with_purpose("embq_subj_modal_vpl_if_subj_be_vpast", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_modal_vpl_if_subj_be_adj", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_modal_vpl_if_subj_modal_be_vpast", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBe), r(VerbPast),
    ], s.clone());

    // =========================================================
    // WH + TO-INFINITIVE: "I know how to swim", "She forgot where to go"
    // =========================================================

    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(Preposition), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vsg_wh_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(Preposition), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_wh_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(Preposition), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpl_wh_to_verb_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(Preposition), r(VerbPl),
        r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // DITRANSITIVE MATRIX: "Tell me what you want", "She told me why he left"
    // =========================================================

    lexicon.add_pattern_with_purpose("embq_imper_obj_wh_subj_vpl", vec![
        r(VerbPl), r(PronounObj), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_obj_wh_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("embq_subj_vpast_obj_if_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s);
}
