// patterns/minor_interrogatives.rs - formulaic question/suggestion openers.
//   "What if she says no?"
//   "How come you are late?"
//   "Why not try again?"
//   "Suppose we leave early."   (declarative suggestion)
//   "Supposing it rains, what then?"
//
// Tagging: wh-initial forms (and anything ending in "?") take the question
// route, so those patterns carry Question purpose; the bare "Suppose ..."
// suggestion is a Sentence. COMPLETE SENTENCES / QUESTIONS.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let q = PatternPurpose::Question;
    use WordType::*;

    // "What if she says no?" ("no" -> Interjection)
    lexicon.add_pattern_with_purpose("minorq_what_if_vsg_no", vec![
        r(QuestionWord), r(Conjunction), r(PronounSubj), r(VerbSg), r(Interjection),
    ], q.clone());
    // "What if we fail tomorrow?"
    lexicon.add_pattern_with_purpose("minorq_what_if_vpl_adv", vec![
        r(QuestionWord), r(Conjunction), r(PronounSubj), r(VerbPl), r(Adverb),
    ], q.clone());
    // "How come you are late?" ("come" -> VerbPl, "you" -> PronounObj)
    lexicon.add_pattern_with_purpose("minorq_how_come_be_adv", vec![
        r(QuestionWord), r(VerbPl), r(PronounObj), r(VerbBe), r(Adverb),
    ], q.clone());
    // "How come you are late?" with "late" as Adjective.
    lexicon.add_pattern_with_purpose("minorq_how_come_be_adj", vec![
        r(QuestionWord), r(VerbPl), r(PronounObj), r(VerbBe), r(Adjective),
    ], q.clone());
    // "Why not try again?"
    lexicon.add_pattern_with_purpose("minorq_why_not_vbase_adv", vec![
        r(QuestionWord), r(Adverb), r(VerbBase), r(Adverb),
    ], q.clone());
    // "Why not ask her?" ("her" resolves to Determiner sentence-finally)
    lexicon.add_pattern_with_purpose("minorq_why_not_vpl_det", vec![
        r(QuestionWord), r(Adverb), r(VerbPl), r(Determiner),
    ], q.clone());
    // "Supposing it rains, what then?" ("then" -> NounSg homograph)
    lexicon.add_pattern_with_purpose("minorq_supposing_vsg_what_then", vec![
        r(VerbIng), r(PronounSubj), r(VerbSg), r(QuestionWord), r(NounSg),
    ], q);

    // "Suppose we leave early." (declarative suggestion)
    lexicon.add_pattern_with_purpose("minorq_suppose_vpl_adv", vec![
        r(VerbBase), r(PronounSubj), r(VerbPl), r(Adverb),
    ], PatternPurpose::Sentence);
}
