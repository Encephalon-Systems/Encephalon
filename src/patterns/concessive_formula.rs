// patterns/concessive_formula.rs - formulaic concessive frames.
//   "Try as he might, he failed."
//   "He was tired, so much so that he slept."
//   "Much as I like it, I cannot buy it."
//
// Tagging: "as" -> Conjunction; clause-final "might" -> Auxiliary; "much" ->
// Determiner; "so that" -> Conjunction + Conjunction. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Try as he might, he failed."
    lexicon.add_pattern_with_purpose("conc_try_as_aux_past", vec![
        r(VerbBase), r(Conjunction), r(PronounSubj), r(Auxiliary), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "He was tired, so much so that he slept."
    lexicon.add_pattern_with_purpose("conc_so_much_so_that", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adverb), r(Determiner),
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "Much as I like it, I cannot buy it."
    lexicon.add_pattern_with_purpose("conc_much_as_aux_vbase", vec![
        r(Determiner), r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj),
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(PronounSubj),
    ], s);
}
