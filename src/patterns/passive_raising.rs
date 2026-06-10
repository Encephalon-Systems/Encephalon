// patterns/passive_raising.rs - passive raising / evidential passives.
//   "He is said to be rich."
//   "She is believed to have left."
//   "There is said to be a problem."
//
// Tagging: SUBJ + VerbBe + VerbPast (participle) + "to" (Preposition) + the
// raised infinitive. "have" resolves to VerbPl in "to have left". COMPLETE
// SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "He is said to be rich."
    lexicon.add_pattern_with_purpose("psv_raise_to_be_adj", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe), r(Adjective),
    ], s.clone());
    // "She is believed to have left."
    lexicon.add_pattern_with_purpose("psv_raise_to_have_vpast", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbPl), r(VerbPast),
    ], s.clone());
    // "He is expected to win."
    lexicon.add_pattern_with_purpose("psv_raise_to_vpl", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbPl),
    ], s.clone());
    // "There is said to be a problem."
    lexicon.add_pattern_with_purpose("psv_raise_there_to_be", vec![
        r(Adverb), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe), r(Determiner), r(NounSg),
    ], s);
}
