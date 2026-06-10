// patterns/view_to_gerund.rs - "with a view to" + gerund purpose idiom.
//   "He trained with a view to winning."
//
// Tagging: Preposition ("with") + Det + NounSg ("view") + Preposition ("to") +
// VerbIng. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "He trained with a view to winning."
    lexicon.add_pattern_with_purpose("viewto_past_ing", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(VerbIng),
    ], s.clone());
    // "She trains with a view to winning."
    lexicon.add_pattern_with_purpose("viewto_vsg_ing", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(VerbIng),
    ], s.clone());
    // "He trained with a view to victory." (gerunds with a noun homograph also
    // resolve to NounSg here, e.g. "with a view to winning the cup" clipped)
    lexicon.add_pattern_with_purpose("viewto_past_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("viewto_vsg_nsg", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(NounSg),
    ], s);
}
