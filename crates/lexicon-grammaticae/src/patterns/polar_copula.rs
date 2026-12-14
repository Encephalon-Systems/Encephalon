// patterns/polar_copula.rs - Inverted copular yes/no questions.
//
// "Is the dog big?", "Is the dog in the box?", "Is the dog a mammal?",
// "Is the chocolate bigger than the box?", "Is the car to the left of the
// house?" — ALL rejected before this module. The only inverted copular
// question the engine had was a PRONOUN subject with a bare adjective
// (`q_is_he_adj`), so even "Is he in the box?" failed. Found by bAbI's
// positional and size tasks, whose every question has this shape; it is
// also some of the most ordinary English a child asks.
//
// The subject is ONE composed noun phrase (`patterns/noun_phrase.rs`), so
// pronouns, names and determiner phrases all reach these frames, and the
// complement varies: adjective, degree adverb + adjective, adjective + PP
// (bigger THAN the box, afraid OF the dog), PP, stacked PPs (to the left OF
// the house), and a predicate nominal. Agreement between the fronted be-form
// and the subject is the matcher's job — `Lexicon::flattenings` exposes the
// subject inside the composed slot — and the negative probe
// (`examples/probe_verdict.rs` on "Is the dogs big?" / "Are the dog big?")
// must keep rejecting.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let np = || Slot::sub(Category::NounPhrase);
    let complements: Vec<Vec<Slot>> = vec![
        vec![r(Adjective)],                                   // big
        vec![r(Adverb), r(Adjective)],                        // very big
        vec![r(Adjective), r(Preposition), np()],             // bigger than the cat
        vec![r(Preposition), np()],                           // in the box
        vec![r(Preposition), np(), r(Preposition), np()],     // to the left of the house
        vec![np()],                                           // a mammal
        vec![r(Adverb)],                                      // here
    ];
    // A coordinated subject ("Are John and Mary here?") takes every
    // complement too. Its number is not its last conjunct's: the agreement
    // check reads "and" as plural and leaves "or" unjudged.
    let subjects: Vec<Vec<Slot>> = vec![
        vec![np()],
        vec![np(), r(Conjunction), np()],
    ];
    let mut n = 0;
    for subject in &subjects {
        for complement in &complements {
            let mut slots = vec![r(VerbBe)];
            slots.extend(subject.iter().cloned());
            slots.extend(complement.iter().cloned());
            lexicon.add_pattern_with_purpose(&format!("polar_be_{n:02}"), slots, PatternPurpose::Question);
            n += 1;
        }
    }
    // The wh-fronted twin with nothing after the subject: "Where are the
    // dogs?", "What are your names?". Only the SINGULAR determiner shapes
    // existed, so every plural one rejected while "Where was the dog?"
    // passed. Agreement is `check_inverted_copula_agreement`'s, which reads
    // the operator after a wh-word.
    lexicon.add_pattern_with_purpose(
        "wh_be_np",
        vec![r(QuestionWord), r(VerbBe), np()],
        PatternPurpose::Question,
    );
}
