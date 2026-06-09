// patterns/embedded_wh_expanded.rs - embedded wh-clauses after verbs / imperatives.
// "She asked where he went", "Tell me why you left", "I wonder how it works",
// "He knows when the train leaves".
//
// Tagging notes: the embedded wh-word → QuestionWord; the embedded clause keeps
// declarative (non-inverted) order. Matrix may be declarative or imperative.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // declarative matrix + embedded wh-clause
    lexicon.add_pattern_with_purpose("embwh_subj_vpast_wh_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vsg_wh_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vpl_wh_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vsg_wh_detnoun_vsg", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vpast_wh_detnoun_vpast", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // imperative matrix + indirect-object + embedded wh-clause: "Tell me why you left"
    lexicon.add_pattern_with_purpose("embwh_imper_pronobj_wh_subj_vpast", vec![
        r(VerbPl), r(PronounObj), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_imper_pronobj_wh_subj_vsg", vec![
        r(VerbPl), r(PronounObj), r(QuestionWord), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_imper_base_pronobj_wh_subj_vpast", vec![
        r(VerbBase), r(PronounObj), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // embedded clause with object
    lexicon.add_pattern_with_purpose("embwh_subj_vsg_wh_subj_vsg_obj", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vpast_wh_subj_vpast_obj", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // embedded clause with copula
    lexicon.add_pattern_with_purpose("embwh_subj_vsg_wh_subj_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vpast_wh_detnoun_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // det+noun matrix subject
    lexicon.add_pattern_with_purpose("embwh_detnoun_vsg_wh_subj_vsg", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("embwh_subj_vpl_wh_detnoun_vsg", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(Determiner), r(NounSg), r(VerbSg),
    ], s);
}
