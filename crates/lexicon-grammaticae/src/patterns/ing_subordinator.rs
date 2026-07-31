// patterns/ing_subordinator.rs - participial subordinators with "that".
//   "Seeing that it is late, we should go."
//   "Considering that he is new, he did well."
//   "Assuming that it works, we win."
//   "Granted that he tried, he still failed."
//
// Tagging: VerbIng (or VerbPast for "granted") + Conjunction ("that") + an
// embedded finite clause + the main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Seeing that it is late, we should go."
    lexicon.add_pattern_with_purpose("ingsub_that_be_adv_aux", vec![
        r(VerbIng), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adverb),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());
    // "Considering that he is new, he did well."
    lexicon.add_pattern_with_purpose("ingsub_that_be_adj_past_adv", vec![
        r(VerbIng), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
        r(PronounSubj), r(VerbPast), r(Adverb),
    ], s.clone());
    // "Assuming that it works, we win."
    lexicon.add_pattern_with_purpose("ingsub_that_vsg_vbase", vec![
        r(VerbIng), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // "Granted that he tried, he still failed."
    lexicon.add_pattern_with_purpose("pastsub_that_past_adv_past", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
        r(PronounSubj), r(Adverb), r(VerbPast),
    ], s);
}
