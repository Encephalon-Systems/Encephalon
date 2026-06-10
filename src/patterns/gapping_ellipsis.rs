// patterns/gapping_ellipsis.rs - gapping coordination (verb elided in conjunct).
//   "She ordered tea, and he coffee."
//   "He bought milk, and she bread."
//
// The repeated verb is gapped from the second conjunct, leaving subject + object
// with no verb. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "She ordered tea, and he coffee." (past verb, gapped second conjunct)
    lexicon.add_pattern_with_purpose("gap_subj_vpast_n_conj_subj_n", vec![
        r(PronounSubj), r(VerbPast), r(NounSg), r(Conjunction), r(PronounSubj), r(NounSg),
    ], s.clone());
    // "She orders tea, and he coffee." (present verb)
    lexicon.add_pattern_with_purpose("gap_subj_vsg_n_conj_subj_n", vec![
        r(PronounSubj), r(VerbSg), r(NounSg), r(Conjunction), r(PronounSubj), r(NounSg),
    ], s);
}
