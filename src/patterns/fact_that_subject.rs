// patterns/fact_that_subject.rs - "the fact that CLAUSE" as sentence subject.
//   "The fact that he lied matters."
//   "The fact that he lied is clear."
//
// Tagging: Det + NounSg + Conjunction ("that") + embedded clause + main
// predicate. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "The fact that he lied matters."
    lexicon.add_pattern_with_purpose("factthat_past_vsg", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast), r(VerbSg),
    ], s.clone());
    // "The fact that he lies matters."
    lexicon.add_pattern_with_purpose("factthat_vsg_vsg", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbSg), r(VerbSg),
    ], s.clone());
    // "The fact that he lied is clear."
    lexicon.add_pattern_with_purpose("factthat_past_be_adj", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast), r(VerbBe), r(Adjective),
    ], s);
}
