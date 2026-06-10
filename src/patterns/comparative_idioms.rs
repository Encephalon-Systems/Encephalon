// patterns/comparative_idioms.rs - fixed comparative/superlative idioms.
//   "It was more of a request than an order."
//   "She is as kind as ever."
//   "He is by far the best player."
//
// Tagging: "more" -> Adverb, "of"/"than"/"by" -> Preposition, the second "as"
// -> Conjunction, "far" -> Adverb. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "It was more of a request than an order."
    lexicon.add_pattern_with_purpose("cmpidiom_more_of_a_than", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "She is as kind as ever."
    lexicon.add_pattern_with_purpose("cmpidiom_as_adj_as_ever", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(Adverb),
    ], s.clone());
    // "He is by far the best player."
    lexicon.add_pattern_with_purpose("cmpidiom_by_far_superlative", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(Adverb), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    // "This team is by far the best team."
    lexicon.add_pattern_with_purpose("cmpidiom_by_far_superlative_detsubj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Preposition), r(Adverb), r(Determiner), r(Adjective), r(NounSg),
    ], s);
}
