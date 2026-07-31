// patterns/due_owing_to.rs - causal "due to / owing to / thanks to" adjuncts.
// "Due to the rain we stayed", "Owing to the strike trains were cancelled",
// "Thanks to her help we finished", "We stayed home due to the storm".
//
// Tagging notes: fronted "due"/"owing" resolves to VerbPast (participle), "to" →
// Preposition, then the NP cause; the main clause follows (or precedes). COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Due to DET NOUN, SUBJ VERB" — sentence-initial "due" resolves to VerbBase
    lexicon.add_pattern_with_purpose("dueto_base_front_det_noun_subj_vpast", vec![
        r(VerbBase), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_base_front_det_noun_subj_vsg", vec![
        r(VerbBase), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_base_front_det_adj_noun_subj_vpast", vec![
        r(VerbBase), r(Preposition), r(Determiner), r(Adjective), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_base_front_det_noun_detnounpl_be_vpast", vec![
        r(VerbBase), r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounPl), r(VerbBe), r(VerbPast),
    ], s.clone());
    // (also keep VerbPast-initial variants for "owing"-style participial fronting)
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_subj_vpast", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_subj_vsg", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_subj_vpl", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_front_det_adj_noun_subj_vpast", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(Adjective), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_detnoun_vpast", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // "Due to DET NOUN, DET NOUNpl were VERBed"
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_detnounpl_be_vpast", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounPl), r(VerbBe), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_subj_be_adj", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // clause-final: "SUBJ VERB due to DET NOUN"
    lexicon.add_pattern_with_purpose("dueto_subj_vpast_due_to_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_subj_vsg_due_to_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_detnoun_vpast_due_to_det_noun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // "Thanks to NP" (thanks → NounPl) fronted
    lexicon.add_pattern_with_purpose("dueto_thanks_to_det_noun_subj_vpast", vec![
        r(NounPl), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_thanks_to_pron_noun_subj_vpast", vec![
        r(NounPl), r(Preposition), r(PronounSubj), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("dueto_front_det_noun_subj_aux_vbase", vec![
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s);
}
