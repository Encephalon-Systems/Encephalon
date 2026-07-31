// patterns/subjunctive_formulas.rs - formulaic subjunctive/irrealis clauses.
//   "It is high time we left."
//   "It is time you went home."
//   "If only she were here."
//   "Be careful lest you fall."
//
// Tagging: "high" -> Adjective, "time" -> NounSg, "lest" -> Conjunction,
// "only" -> Adverb after "if". COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "It is high time we left."
    lexicon.add_pattern_with_purpose("subjf_high_time_past", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "It is time we left."
    lexicon.add_pattern_with_purpose("subjf_time_past", vec![
        r(PronounSubj), r(VerbBe), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "It is time you went home." ("you" resolves to PronounObj here)
    lexicon.add_pattern_with_purpose("subjf_time_obj_past_nsg", vec![
        r(PronounSubj), r(VerbBe), r(NounSg), r(PronounObj), r(VerbPast), r(NounSg),
    ], s.clone());
    // "If only she were here."
    lexicon.add_pattern_with_purpose("subjf_if_only_were_adv", vec![
        r(Conjunction), r(Adverb), r(PronounSubj), r(VerbBe), r(Adverb),
    ], s.clone());
    // "If only she were happy."
    lexicon.add_pattern_with_purpose("subjf_if_only_were_adj", vec![
        r(Conjunction), r(Adverb), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    // "Be careful lest you fall."
    lexicon.add_pattern_with_purpose("subjf_be_adj_lest_vbase", vec![
        r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // "She whispered lest he fall."
    lexicon.add_pattern_with_purpose("subjf_past_lest_vbase", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // "He hid lest he be caught."
    lexicon.add_pattern_with_purpose("subjf_past_lest_be_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbPast),
    ], s);
}
