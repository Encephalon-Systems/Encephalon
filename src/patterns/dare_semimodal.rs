// patterns/dare_semimodal.rs - the semi-modal "dare" without do-support.
//   "He dare not speak."
//   "She dare not move."
//   "Dare we hope?"
//
// As a modal, "dare" takes a bare complement and negates directly with "not"
// (no inflection, no do-support). Tagging: "dare" -> VerbBase, "not" -> Adverb,
// the complement verb -> VerbBase. COMPLETE SENTENCES / QUESTIONS.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "He dare not speak."
    lexicon.add_pattern_with_purpose("dare_subj_not_vbase", vec![
        r(PronounSubj), r(VerbBase), r(Adverb), r(VerbBase),
    ], s.clone());
    // "He dare not say a word." (complement takes its own object)
    lexicon.add_pattern_with_purpose("dare_subj_not_vbase_det_n", vec![
        r(PronounSubj), r(VerbBase), r(Adverb), r(VerbBase), r(Determiner), r(NounSg),
    ], s);

    // "Dare we hope?" (modal inversion)
    lexicon.add_pattern_with_purpose("dare_inv_subj_vbase", vec![
        r(VerbBase), r(PronounSubj), r(VerbBase),
    ], PatternPurpose::Question);
}
