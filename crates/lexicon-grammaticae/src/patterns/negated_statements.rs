// patterns/negated_statements.rs - do-support negation in declarative order.
//
// "I don't like dogs.", "He doesn't like dogs.", "Tom doesn't like dogs." and
// "The man doesn't like dogs." all REJECTED with correct tags, while "I don't
// like broccoli." passed: negation.rs was authored one shape at a time and the
// present tense never got a plural object, a name subject or a noun-phrase
// subject (the past tense had some of them). These frames compose a subject
// (pronoun, noun phrase, or "X and Y") with do/does/did + not (+ one adverb),
// a bare main verb, and a complement — the shape the perfect got in
// perfect_statements.rs. Agreement between subject and do-form is the
// matcher's agreement walk and the existing do-support checks.
//
// A slot names a TAG, so the operator slot is any finite verb; the frames are
// `licensed` (social_questions.rs) only when the words carry do/does/did
// followed by "not" — else "He wants not eat apples." would match.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let np = || Slot::sub(Category::NounPhrase);
    let subjects: [fn() -> Vec<Slot>; 4] = [
        || vec![Slot::sub(Category::NounPhrase)],
        || vec![Slot::sub(Category::NounPhrase), r(Conjunction), Slot::sub(Category::NounPhrase)],
        || vec![r(PronounSubj)],
        || vec![r(PronounSg3)],
    ];
    // do (VerbPl), does (VerbSg), did (VerbPast).
    let operators = [VerbPl, VerbSg, VerbPast];
    // The main verb resolves VerbPl ("like") or VerbBase ("swim").
    let mains = [VerbPl, VerbBase];
    let complements: Vec<Vec<Slot>> = vec![
        vec![],
        vec![r(PronounObj)],
        vec![np()],
        vec![r(Adverb)],
        vec![r(Preposition), np()],
        vec![np(), r(Preposition), np()],
        vec![r(PronounObj), r(Preposition), np()],
        vec![np(), r(Adverb)],
        vec![r(PronounObj), r(Adverb)],
        vec![r(Preposition), r(VerbPl)],
        vec![r(Preposition), r(VerbPl), np()],
    ];
    for (si, subj) in subjects.iter().enumerate() {
        for (oi, op) in operators.iter().enumerate() {
            // A coordinated subject is plural: "does" cannot follow it; and a
            // third-person singular pronoun cannot take "do" (the ratchet
            // caught "it do not…" authored as a frame).
            if (si == 1 && *op == VerbSg) || (si == 3 && *op == VerbPl) {
                continue;
            }
            for (mi, main) in mains.iter().enumerate() {
                for (ci, comp) in complements.iter().enumerate() {
                    let mut v = subj();
                    v.extend([r(op.clone()), r(Adverb), Slot::opt(Adverb), r(main.clone())]);
                    v.extend(comp.iter().cloned());
                    lexicon.add_pattern_with_purpose(
                        &format!("neg_st_{si}{oi}{mi}_{ci}"), v, PatternPurpose::Negative);
                }
            }
        }
    }
}
