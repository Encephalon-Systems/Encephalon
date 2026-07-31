// patterns/pseudo_coordination.rs - "come/go/try and VERB" pseudo-coordination.
//   "Come and see the view." / "Try and finish the work." / "Go and get it."
// The first verb is bleached; "and VERB" carries the real predicate. These are
// imperative-style COMPLETE SENTENCES.
//
// Tagging: leading verb -> VerbPl/VerbBase, "and" -> Conjunction, second verb -> VerbPl/VerbBase.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("pscoord_vpl_and_vpl_detnoun", vec![
        r(VerbPl), r(Conjunction), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vbase_and_vpl_detnoun", vec![
        r(VerbBase), r(Conjunction), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vpl_and_vpl_detnounpl", vec![
        r(VerbPl), r(Conjunction), r(VerbPl), r(Determiner), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vpl_and_vpl", vec![
        r(VerbPl), r(Conjunction), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vbase_and_vbase_detnoun", vec![
        r(VerbBase), r(Conjunction), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vpl_and_vpl_obj", vec![
        r(VerbPl), r(Conjunction), r(VerbPl), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vpl_and_vpl_prep_detnoun", vec![
        r(VerbPl), r(Conjunction), r(VerbPl), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("pscoord_vbase_and_vpl_detadjnoun", vec![
        r(VerbBase), r(Conjunction), r(VerbPl), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    // "be sure and VERB", "go ahead and VERB"
    lexicon.add_pattern_with_purpose("pscoord_vpl_adv_and_vpl_detnoun", vec![
        r(VerbPl), r(Adverb), r(Conjunction), r(VerbPl), r(Determiner), r(NounSg),
    ], s);
}
