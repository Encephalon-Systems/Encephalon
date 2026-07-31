// patterns/need_want_gerund.rs - "need/want + gerund" with passive meaning, plus
// "need/want + to-infinitive".
// "It wants fixing", "The car needs washing", "This needs doing",
// "It needs to be fixed", "They want to leave".
//
// Tagging notes: "wants" → VerbSg, then the gerund → NounSg/VerbIng ("fixing").
// "needs" sometimes resolves to a NounPl homograph, so a determiner-noun-led
// variant is included for "The car needs washing". All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // "it/this wants/needs + gerund" (passive gerund)
    // "It wants fixing"
    // =========================================================
    lexicon.add_pattern_with_purpose("needg_sg_gerund_noun", vec![
        r(PronounSubj), r(VerbSg), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_sg_gerund_ing", vec![
        r(PronounSubj), r(VerbSg), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_pl_gerund_ing", vec![
        r(PronounSubj), r(VerbPl), r(VerbIng),
    ], s.clone());

    // determiner-noun subject: "The car needs washing"
    // ("needs" may tag NounPl, so accept both the verb and the noun reading)
    lexicon.add_pattern_with_purpose("needg_np_vsg_gerund_ing", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_np_nounpl_gerund_ing", vec![
        r(Determiner), r(NounSg), r(NounPl), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_np_vsg_gerund_noun", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(NounSg),
    ], s.clone());

    // =========================================================
    // "need/want + to-infinitive"
    // "It needs to be fixed", "They want to leave"
    // =========================================================
    lexicon.add_pattern_with_purpose("needg_sg_to_be_pp", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBe), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_pl_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_sg_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_np_sg_to_be_pp", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Preposition), r(VerbBe), r(VerbPast),
    ], s.clone());

    // "need + object + gerund/participle": "It needs a coat of paint"
    lexicon.add_pattern_with_purpose("needg_sg_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("needg_pl_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s);
}
