// patterns/negative_adverbial_inversion.rs - fronted restrictive adverbial + did-inversion.
//   "Not until midnight did he sleep."
//   "Only after dinner did she relax."
//
// Tagging: Adverb ("not"/"only") + Preposition + NounSg + "did" (VerbPast) +
// subject + bare verb. The negative route falls back to Sentence patterns, so
// Sentence purpose covers both. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Not until midnight did he sleep." ("sleep" resolves to VerbPl)
    lexicon.add_pattern_with_purpose("negadv_inv_did_vpl", vec![
        r(Adverb), r(Preposition), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbPl),
    ], s.clone());
    // "Only after dinner did she relax."
    lexicon.add_pattern_with_purpose("negadv_inv_did_vbase", vec![
        r(Adverb), r(Preposition), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbBase),
    ], s);
}
