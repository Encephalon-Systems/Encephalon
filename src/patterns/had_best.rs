// patterns/had_best.rs - quasi-modal "had best" advice.
//   "You had best leave now."
//
// Tagging: "had" -> VerbPast, "best" -> Adjective, and the bare verb after it
// resolves to a NounSg homograph ("leave"), so both realizations are listed.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "You had best leave now." ("leave" -> NounSg homograph)
    lexicon.add_pattern_with_purpose("hadbest_nsg_adv", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(NounSg), r(Adverb),
    ], s.clone());
    // Same frame when the verb keeps its VerbBase tag ("You had best go now.")
    lexicon.add_pattern_with_purpose("hadbest_vbase_adv", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(VerbBase), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hadbest_vbase", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(VerbBase),
    ], s);
}
