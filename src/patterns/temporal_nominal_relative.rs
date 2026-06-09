// patterns/temporal_nominal_relative.rs - "the moment/minute/instant/day SUBJ VERB"
// nominal-relative temporal adjuncts that head a clause:
//   "The moment he arrived, we left." / "The day she called, everything changed."
//   "We left the moment he arrived."
//
// Tagging: "the moment" resolves to Determiner + NounSg, then a tenseless finite
// clause follows. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // Fronted: "The MOMENT SUBJ VERBed, SUBJ VERBed"
    lexicon.add_pattern_with_purpose("tnr_front_subj_past_subj_past", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_front_subj_past_subj_past_obj", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_front_subj_sg_subj_sg", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_front_subj_past_subj_aux_base", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_front_detnoun_past_detnoun_past", vec![
        r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_front_subj_past_detnoun_past", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // Clause-final: "SUBJ VERBed the MOMENT SUBJ VERBed"
    lexicon.add_pattern_with_purpose("tnr_final_subj_past_the_moment_subj_past", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_final_subj_sg_the_moment_subj_sg", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_final_detnoun_past_the_moment_subj_past", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_final_subj_past_obj_the_moment_subj_past", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // "The MOMENT SUBJ VERBed, SUBJ VERBed ADV"
    lexicon.add_pattern_with_purpose("tnr_front_subj_past_subj_past_adv", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tnr_front_subj_be_adj_subj_past", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s);
}
