// patterns/many_a_singular.rs - literary "many a" + singular noun.
//   "Many a man has tried."
//   "Many a night she cried."
//
// Tagging: "many" and "a" both resolve to Determiner, so the construction is
// the only common source of a Det + Det + NounSg prefix. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Many a man has tried."
    lexicon.add_pattern_with_purpose("manya_nsg_vsg_vpast", vec![
        r(Determiner), r(Determiner), r(NounSg), r(VerbSg), r(VerbPast),
    ], s.clone());
    // "Many a man tried."
    lexicon.add_pattern_with_purpose("manya_nsg_vpast", vec![
        r(Determiner), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "Many a night she cried." (fronted temporal NP)
    lexicon.add_pattern_with_purpose("manya_nsg_subj_vpast", vec![
        r(Determiner), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s);
}
