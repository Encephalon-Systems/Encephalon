// patterns/absolute_extended.rs - further absolute/free-adjunct constructions.
//   "There being no objection, we proceeded."
//   "The rules notwithstanding, he entered."
//   "There is no denying that she won."
//
// Tagging: "there" -> Adverb, "no" -> Interjection, "notwithstanding" ->
// Adverb after the NP, the gerund ("denying") -> NounSg. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "There being no objection, we proceeded."
    lexicon.add_pattern_with_purpose("abs_there_being_no_nsg", vec![
        r(Adverb), r(VerbIng), r(Interjection), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "The rules notwithstanding, he entered."
    lexicon.add_pattern_with_purpose("abs_npl_notwithstanding", vec![
        r(Determiner), r(NounPl), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "There is no denying that she won." (gerund -> NounSg)
    lexicon.add_pattern_with_purpose("abs_no_denying_that_past", vec![
        r(Adverb), r(VerbBe), r(Interjection), r(NounSg), r(Conjunction),
        r(PronounSubj), r(VerbPast),
    ], s);

    // "What with the rain and the wind, we stayed home." The wh-initial opener
    // forces the question route even though this is a declarative absolute, so
    // the frame is registered with Question purpose. ("what" -> QuestionWord)
    lexicon.add_pattern_with_purpose("abs_what_with_npl_clause", vec![
        r(QuestionWord), r(Preposition), r(Determiner), r(NounSg), r(Conjunction),
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(NounSg),
    ], PatternPurpose::Question);
}
