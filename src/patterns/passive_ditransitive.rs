// patterns/passive_ditransitive.rs - passives with a retained object.
//   "He was given a book."
//   "She was told the truth."
//   "The student was offered a job."
//
// Tagging: SUBJ + VerbBe + VerbPast (participle) + the retained object NP.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "He was given a book."
    lexicon.add_pattern_with_purpose("psv_ditr_pron_detnoun", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "They were offered jobs."
    lexicon.add_pattern_with_purpose("psv_ditr_pron_npl", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(NounPl),
    ], s.clone());
    // "The student was offered a job."
    lexicon.add_pattern_with_purpose("psv_ditr_detnoun_detnoun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(VerbPast), r(Determiner), r(NounSg),
    ], s);
}
