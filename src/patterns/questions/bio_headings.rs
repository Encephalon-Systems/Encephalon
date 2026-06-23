// patterns/questions/bio_headings.rs - Biographical section-heading questions.
//
// Every biography in the corpus opens its sections with the same wh-headings:
// "Who Was David Walker?", "Who Were Ellen and William Craft?", "When and Where
// Was Frederick Douglass Born?". The markdown reader strips the "?", but the
// validator still routes a wh-initial sentence through the question matcher, so
// these need Question-purpose patterns. Multi-token names ("Frances Ellen Watkins
// Harper") are collapsed to a single ProperNoun before matching.
//
// Names use the "q_" prefix so the questions coordinator tags them Question.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let q = PatternPurpose::Question;

    // "Who was David Walker" / "Who were Ellen Craft"
    lexicon.add_pattern_with_priority_and_purpose("q_who_was_name", vec![
        r(QuestionWord), r(VerbBe), r(ProperNoun),
    ], 200, q.clone());

    // "Who were Ellen and William Craft" (two coordinated names)
    lexicon.add_pattern_with_priority_and_purpose("q_who_was_name_and_name", vec![
        r(QuestionWord), r(VerbBe), r(ProperNoun), r(Conjunction), r(ProperNoun),
    ], 200, q.clone());

    // "When and where was David Walker born"
    lexicon.add_pattern_with_priority_and_purpose("q_when_and_where_born", vec![
        r(QuestionWord), r(Conjunction), r(QuestionWord),
        r(VerbBe), r(ProperNoun), r(VerbPast),
    ], 200, q.clone());

    // "When was X born" / "Where was X born" (single wh-word variant)
    lexicon.add_pattern_with_priority_and_purpose("q_when_was_name_born", vec![
        r(QuestionWord), r(VerbBe), r(ProperNoun), r(VerbPast),
    ], 200, q.clone());
}
