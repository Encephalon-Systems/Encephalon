// patterns/no_matter_wh.rs - concessive "no matter" + wh-clause.
//   "No matter what happens, we will go."
//   "No matter how hard he tries, he fails."
//
// Tagging: "no" -> Interjection, "matter" -> NounSg, in-situ "what" ->
// PronounSubj, "how" -> QuestionWord. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "No matter what happens, we will go."
    lexicon.add_pattern_with_purpose("nomatter_what_vsg_aux", vec![
        r(Interjection), r(NounSg), r(PronounSubj), r(VerbSg),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());
    // "No matter what happens, we go."
    lexicon.add_pattern_with_purpose("nomatter_what_vsg_vpl", vec![
        r(Interjection), r(NounSg), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbPl),
    ], s.clone());
    // "No matter how hard he tries, he fails."
    lexicon.add_pattern_with_purpose("nomatter_how_adj_vsg_vsg", vec![
        r(Interjection), r(NounSg), r(QuestionWord), r(Adjective),
        r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s);
}
