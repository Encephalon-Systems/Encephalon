// patterns/complex_subordinator_noun.rs - noun-based complex subordinators.
//   "I will help on condition that you listen."
//   "In the event that it rains, we will cancel."
//   "He ran for fear that he would be caught."
//   "I agree to the extent that it is fair."
//
// Tagging: a Preposition (or Conjunction for "for") + noun + Conjunction
// ("that") introduces the embedded clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "I will help on condition that you listen."
    lexicon.add_pattern_with_purpose("nounsub_on_condition_that", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Preposition), r(NounSg),
        r(Conjunction), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // "In the event that it rains, we will cancel."
    lexicon.add_pattern_with_purpose("nounsub_in_event_that", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj),
        r(VerbSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    // "He ran for fear that he would be caught." ("fear" -> VerbBase homograph)
    lexicon.add_pattern_with_purpose("nounsub_for_fear_that", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(VerbBase), r(Conjunction),
        r(PronounSubj), r(Auxiliary), r(VerbBe), r(VerbPast),
    ], s.clone());
    // "I agree to the extent that it is fair."
    lexicon.add_pattern_with_purpose("nounsub_to_extent_that", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(Determiner), r(NounSg),
        r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s);
}
