// patterns/each_of_partitive.rs - singular quantifier + "of" partitive subject.
//   "Each of the boys has a bike."
//   "Each of the girls works."
//
// Tagging: Determiner ("each"/"every") + Preposition ("of") + plural NP, with
// singular agreement on the verb. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Each of the boys has a bike."
    lexicon.add_pattern_with_purpose("eachof_npl_vsg_obj", vec![
        r(Determiner), r(Preposition), r(Determiner), r(NounPl), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    // "Each of the boys works."
    lexicon.add_pattern_with_purpose("eachof_npl_vsg", vec![
        r(Determiner), r(Preposition), r(Determiner), r(NounPl), r(VerbSg),
    ], s.clone());
    // "Each of them works."
    lexicon.add_pattern_with_purpose("eachof_pron_vsg", vec![
        r(Determiner), r(Preposition), r(PronounObj), r(VerbSg),
    ], s);
}
