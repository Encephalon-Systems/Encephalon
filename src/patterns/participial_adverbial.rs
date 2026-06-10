// patterns/participial_adverbial.rs - fronted participle clauses.
//   "Once finished, the report was sent."
//   "While walking home, I saw a fox."
//   "When asked, she refused."
//
// Tagging: "once" -> Adverb, "while" -> Conjunction. "When asked, ..." starts
// with a wh-word, so the validator routes it down the question path: that
// pattern must carry Question purpose even though it is declarative.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Once finished, the report was sent."
    lexicon.add_pattern_with_purpose("part_adv_once_vpast_passive", vec![
        r(Adverb), r(VerbPast), r(Determiner), r(NounSg), r(VerbBe), r(VerbPast),
    ], s.clone());
    // "While walking home, I saw a fox." ("saw" resolves to VerbBase)
    lexicon.add_pattern_with_purpose("part_adv_while_ing_vbase", vec![
        r(Conjunction), r(VerbIng), r(NounSg), r(PronounSubj), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("part_adv_while_ing_vpast", vec![
        r(Conjunction), r(VerbIng), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s);
    // "When asked, she refused." (wh-initial -> question route)
    lexicon.add_pattern_with_purpose("part_adv_when_vpast", vec![
        r(QuestionWord), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], PatternPurpose::Question);
}
