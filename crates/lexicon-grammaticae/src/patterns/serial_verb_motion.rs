// patterns/serial_verb_motion.rs - bare serial verbs after come/go imperatives.
//   "Go get the keys."
//   "Come catch me if you can."
//
// Tagging: the imperative motion verb resolves to VerbPl, the serial verb to
// VerbBase, so the VerbPl + VerbBase prefix marks the construction.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Go get the keys."
    lexicon.add_pattern_with_purpose("serial_go_v_det_npl", vec![
        r(VerbPl), r(VerbBase), r(Determiner), r(NounPl),
    ], s.clone());
    // "Go get the key."
    lexicon.add_pattern_with_purpose("serial_go_v_det_nsg", vec![
        r(VerbPl), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    // "Come catch me if you can."
    lexicon.add_pattern_with_purpose("serial_come_v_pron_if_aux", vec![
        r(VerbPl), r(VerbBase), r(PronounObj), r(Conjunction), r(PronounSubj), r(Auxiliary),
    ], s.clone());
    // "Come catch me."
    lexicon.add_pattern_with_purpose("serial_come_v_pron", vec![
        r(VerbPl), r(VerbBase), r(PronounObj),
    ], s.clone());
    // "If you want me, then come catch me if you can."
    // ("then" -> NounSg homograph; the bare "Then come catch me ..." opener is
    // still rejected by the subject-agreement walk and needs a resolver fix.)
    lexicon.add_pattern_with_purpose("serial_if_want_then_come_v", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounObj),
        r(NounSg), r(VerbPl), r(VerbBase), r(PronounObj),
        r(Conjunction), r(PronounSubj), r(Auxiliary),
    ], s);
}
