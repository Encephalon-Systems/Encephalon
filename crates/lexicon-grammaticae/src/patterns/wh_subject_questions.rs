// patterns/wh_subject_questions.rs - Wh-SUBJECT questions ("Who ate the food?").
//
// Found missing by examples/probe_wave3.rs. This is the in-situ subject case:
// the wh word IS the subject, so there is no do-support and no inversion —
// which is exactly why it fell between the existing frames. The object case
// ("What did they eat?") inverts and already lives in the wh-fronting frames;
// the determiner case ("Which boy eats the food?") is in gap_closers.rs.
//
// Every signature is quoted from what the resolver ACTUALLY produces (the
// corpus ratchet is zero, so a pattern the generator cannot satisfy is a test
// failure). Note "who"/"what" resolve to QuestionWord, and the verb tag after
// them is whatever the lexicon gives that form — "saw" comes back VerbPl, not
// VerbPast, so both tags need frames.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let q = PatternPurpose::Question;

    // ── Past-tense wh subject ────────────────────────────────────────────────
    // "Who ate the food?" / "What broke the window?"
    //   → [QuestionWord, VerbPast, Determiner, NounSg]
    lexicon.add_pattern_with_purpose("whsubj_vpast_det_nsg", vec![
        r(QuestionWord), r(VerbPast), r(Determiner), r(NounSg)
    ], q.clone());
    lexicon.add_pattern_with_purpose("whsubj_vpast_det_npl", vec![
        r(QuestionWord), r(VerbPast), r(Determiner), r(NounPl)
    ], q.clone());
    // "Who saw them?" / "Who told them?" → [QuestionWord, VerbPast, PronounObj]
    // ("saw" only reaches VerbPast via the wh-subject retag rule in
    // resolve_sentence; there is deliberately NO VerbPl frame here, or
    // "Who eat the food?" would validate.)
    lexicon.add_pattern_with_purpose("whsubj_vpast_pronobj", vec![
        r(QuestionWord), r(VerbPast), r(PronounObj)
    ], q.clone());
    // "Who left?" — bare intransitive.
    lexicon.add_pattern_with_purpose("whsubj_vpast", vec![
        r(QuestionWord), r(VerbPast)
    ], q.clone());

    // ── Present-tense wh subject ────────────────────────────────────────────
    // "Who eats the food?" → [QuestionWord, VerbSg, Determiner, NounSg]
    // The wh subject is 3rd-singular, so the verb is VerbSg.
    lexicon.add_pattern_with_purpose("whsubj_vsg_det_nsg", vec![
        r(QuestionWord), r(VerbSg), r(Determiner), r(NounSg)
    ], q.clone());
    lexicon.add_pattern_with_purpose("whsubj_vsg_det_npl", vec![
        r(QuestionWord), r(VerbSg), r(Determiner), r(NounPl)
    ], q.clone());
    // "Who wants them?" → [QuestionWord, VerbSg, PronounObj]
    lexicon.add_pattern_with_purpose("whsubj_vsg_pronobj", vec![
        r(QuestionWord), r(VerbSg), r(PronounObj)
    ], q.clone());
    // "Who cares?" — bare intransitive present.
    lexicon.add_pattern_with_purpose("whsubj_vsg", vec![
        r(QuestionWord), r(VerbSg)
    ], q.clone());

    // ── Modal / auxiliary wh subject ────────────────────────────────────────
    // "Who will eat the food?"
    //   → [QuestionWord, Auxiliary, VerbPl, Determiner, NounSg]
    // ("eat" after the modal comes back VerbPl, not VerbBase.)
    lexicon.add_pattern_with_purpose("whsubj_aux_vpl_det_nsg", vec![
        r(QuestionWord), r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg)
    ], q.clone());
    lexicon.add_pattern_with_purpose("whsubj_aux_vbase_det_nsg", vec![
        r(QuestionWord), r(Auxiliary), r(VerbBase), r(Determiner), r(NounSg)
    ], q.clone());
    // "Who will help them?"
    lexicon.add_pattern_with_purpose("whsubj_aux_vpl_pronobj", vec![
        r(QuestionWord), r(Auxiliary), r(VerbPl), r(PronounObj)
    ], q.clone());
    // "Who can go?"
    lexicon.add_pattern_with_purpose("whsubj_aux_vpl", vec![
        r(QuestionWord), r(Auxiliary), r(VerbPl)
    ], q.clone());
}
