// patterns/object_extraposition.rs - anticipatory "it" as object.
//   "I find it hard to believe."
//   "She made it clear that she was angry."
//
// Tagging: the dummy "it" resolves to PronounSubj in object position; "clear"
// resolves to a VerbBase homograph after "it", so both Adjective and VerbBase
// variants are listed. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "I find it hard to believe."
    lexicon.add_pattern_with_purpose("itobj_vbase_adj_inf", vec![
        r(PronounSubj), r(VerbBase), r(PronounSubj), r(Adjective), r(Preposition), r(VerbPl),
    ], s.clone());
    // "She finds it hard to believe."
    lexicon.add_pattern_with_purpose("itobj_vsg_adj_inf", vec![
        r(PronounSubj), r(VerbSg), r(PronounSubj), r(Adjective), r(Preposition), r(VerbPl),
    ], s.clone());
    // "She found it hard to believe."
    lexicon.add_pattern_with_purpose("itobj_vpast_adj_inf", vec![
        r(PronounSubj), r(VerbPast), r(PronounSubj), r(Adjective), r(Preposition), r(VerbPl),
    ], s.clone());
    // "She made it clear that she was angry." ("clear" -> VerbBase homograph)
    lexicon.add_pattern_with_purpose("itobj_vpast_clear_that_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbBase), r(Conjunction),
        r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    // Same frame if "clear" resolves to Adjective instead.
    lexicon.add_pattern_with_purpose("itobj_vpast_adj_that_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounSubj), r(Adjective), r(Conjunction),
        r(PronounSubj), r(VerbBe), r(Adjective),
    ], s);
}
