// patterns/exclamatory_inversion.rs - exclamatory inversion frames.
//   "Am I ever tired!"
//   "Boy, did I get lucky."
//
// Tagging: the fronted "Boy" interjection-like noun resolves to NounSg, the
// emphatic "did" to VerbPast. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Am I ever tired!"
    lexicon.add_pattern_with_purpose("exclinv_be_pron_ever_adj", vec![
        r(VerbBe), r(PronounSubj), r(Adverb), r(Adjective),
    ], s.clone());
    // "Boy, did I get lucky."
    lexicon.add_pattern_with_purpose("exclinv_nsg_did_get_adj", vec![
        r(NounSg), r(VerbPast), r(PronounSubj), r(VerbBase), r(Adjective),
    ], s);
}
