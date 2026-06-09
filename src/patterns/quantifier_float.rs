// patterns/quantifier_float.rs - floating quantifiers "all/both/each" after subject.
// "The boys all left", "They both agreed", "We each paid",
// "The students all passed the exam".
//
// Tagging notes: floated "all"/"both"/"each" resolve to Adjective sitting between the
// subject and the verb. The verb still agrees with the head subject. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "DET NOUNpl QUANT VERBpast"
    lexicon.add_pattern_with_purpose("qfloat_detnounpl_q_vpast", vec![
        r(Determiner), r(NounPl), r(Adjective), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_detnounpl_q_vpl", vec![
        r(Determiner), r(NounPl), r(Adjective), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_detnounpl_q_vpast_obj", vec![
        r(Determiner), r(NounPl), r(Adjective), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_detnounpl_q_vpl_obj", vec![
        r(Determiner), r(NounPl), r(Adjective), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // "PRON QUANT VERBpast" ("They both agreed")
    lexicon.add_pattern_with_purpose("qfloat_pron_q_vpast", vec![
        r(PronounSubj), r(Adjective), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_q_vpl", vec![
        r(PronounSubj), r(Adjective), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_q_vpast_obj", vec![
        r(PronounSubj), r(Adjective), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_q_vpl_obj", vec![
        r(PronounSubj), r(Adjective), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_q_vpl_pronobj", vec![
        r(PronounSubj), r(Adjective), r(VerbPl), r(PronounObj),
    ], s.clone());

    // floated quantifier after auxiliary: "They have all left", "They will both come"
    lexicon.add_pattern_with_purpose("qfloat_pron_aux_q_vbase", vec![
        r(PronounSubj), r(Auxiliary), r(Adjective), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_be_q_ving", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_vsg_q_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adjective),
    ], s.clone());

    // copular: "The boys are all happy"
    lexicon.add_pattern_with_purpose("qfloat_detnounpl_be_q_adj", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(Adjective), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_pron_be_q_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("qfloat_detnounpl_q_vpl_adv", vec![
        r(Determiner), r(NounPl), r(Adjective), r(VerbPl), r(Adverb),
    ], s);
}
