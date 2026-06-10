// patterns/optative_formula.rs - formulaic optatives and blessings.
//   "May the best team win."
//   "Long live the king."
//   "Let there be light."
//
// Tagging: optative "may" resolves to VerbBase, "best" to a NounSg homograph,
// and "light" to a VerbPl homograph, so the slot sequences mirror those
// resolutions. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "May the best team win." ("best" -> NounSg homograph)
    lexicon.add_pattern_with_purpose("optative_may_det_nsg_nsg_vbase", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(NounSg), r(VerbBase),
    ], s.clone());
    // "May the team win."
    lexicon.add_pattern_with_purpose("optative_may_det_nsg_vbase", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(VerbBase),
    ], s.clone());
    // "Long live the king."
    lexicon.add_pattern_with_purpose("optative_long_live", vec![
        r(Adjective), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    // "Let there be light." ("light" -> VerbPl homograph; NounSg variant too)
    lexicon.add_pattern_with_purpose("optative_let_there_be_vpl", vec![
        r(VerbBase), r(Adverb), r(VerbBe), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("optative_let_there_be_nsg", vec![
        r(VerbBase), r(Adverb), r(VerbBe), r(NounSg),
    ], s);
}
