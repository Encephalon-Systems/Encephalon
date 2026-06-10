// patterns/not_that_clause.rs - dismissive "not that ..." clauses.
//   "Not that I care."
//   "Not that it matters."
//
// Tagging: "not" -> Adverb, "that" -> Conjunction. These sentences always take
// the negative route, so the patterns carry Negative purpose to keep the
// short Adverb + Conjunction shape off the general sentence route.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let n = PatternPurpose::Negative;
    use WordType::*;

    // "Not that I care."
    lexicon.add_pattern_with_purpose("notthat_vbase", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbBase),
    ], n.clone());
    // "Not that it matters."
    lexicon.add_pattern_with_purpose("notthat_vsg", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], n.clone());
    // "Not that it mattered."
    lexicon.add_pattern_with_purpose("notthat_vpast", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], n);
}
