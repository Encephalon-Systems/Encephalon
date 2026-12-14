// patterns/compass_questions.rs - Questions about where places lie.
//
// "What is west of the kitchen?", "What is the bathroom east of?" and "How do
// you go from the bathroom to the hallway?" — the three question shapes of
// bAbI's map tasks (4 and 19), and ordinary questions about a map. All three
// rejected: no wh-SUBJECT copular frame took an adjective + PP, no frame
// stranded the preposition, and no how-question carried two PPs.
//
// Subjects are ONE composed noun phrase (`patterns/noun_phrase.rs`). The
// do-question's operator must agree with that subject; that is the matcher's
// agreement walk through the composed slot, and the negative probe ("How does
// you go…", "What are the bathroom east of?") must keep rejecting.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let np = || Slot::sub(Category::NounPhrase);
    let frames: Vec<(&str, Vec<Slot>)> = vec![
        // What is west of the kitchen?
        ("compass_q_wh_subj", vec![r(QuestionWord), r(VerbBe), r(Adjective), r(Preposition), np()]),
        // What is the bathroom east of?   (stranded preposition)
        ("compass_q_stranded", vec![r(QuestionWord), r(VerbBe), np(), r(Adjective), r(Preposition)]),
        // How do you go from the bathroom to the hallway?
        ("compass_q_how_pl", vec![r(QuestionWord), r(VerbPl), np(), r(VerbPl), r(Preposition), np(), r(Preposition), np()]),
        ("compass_q_how_base", vec![r(QuestionWord), r(VerbPl), np(), r(VerbBase), r(Preposition), np(), r(Preposition), np()]),
        ("compass_q_how_sg", vec![r(QuestionWord), r(VerbSg), np(), r(VerbBase), r(Preposition), np(), r(Preposition), np()]),
        ("compass_q_how_sg_pl", vec![r(QuestionWord), r(VerbSg), np(), r(VerbPl), r(Preposition), np(), r(Preposition), np()]),
    ];
    for (name, slots) in frames {
        lexicon.add_pattern_with_purpose(name, slots, PatternPurpose::Question);
    }
}
