// patterns/perfect_statements.rs - The perfect in declarative order.
//
// "She had seen it.", "They had gone home.", "He has never gone home." and
// "They have not gone home." all rejected with correct tags: the perfect was
// authored piecemeal (pronoun subject × one complement at a time), and much of
// what passed did so through the `trailing_adjunct` fallback. These frames
// compose a noun-phrase subject (plain or coordinated) with has/have/had —
// optionally after a modal ("would HAVE come") and before one adverb or `not`
// — a participle, and a complement. Agreement between the subject and
// has/have is the matcher's agreement walk.
//
// A slot names a TAG, so the auxiliary slot is any finite verb; the frames are
// `licensed` (social_questions.rs) only when the words carry has/have/had
// before a participle — else "She saw ate it." would match.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let np = || Slot::sub(Category::NounPhrase);
    let subjects: [fn() -> Vec<Slot>; 2] = [
        || vec![Slot::sub(Category::NounPhrase)],
        || vec![Slot::sub(Category::NounPhrase), r(Conjunction), Slot::sub(Category::NounPhrase)],
    ];
    // has (VerbSg), have (VerbPl), had (VerbPast).
    let auxes = [VerbSg, VerbPl, VerbPast];
    let complements: Vec<Vec<Slot>> = vec![
        vec![],
        vec![r(PronounObj)],
        vec![np()],
        vec![r(Adverb)],
        vec![r(Preposition), np()],
        vec![r(PronounObj), r(Preposition), np()],
        vec![np(), r(Preposition), np()],
        vec![r(PronounObj), r(Adverb)],
        vec![np(), r(Adverb)],
    ];
    for (si, subj) in subjects.iter().enumerate() {
        for (ai, aux) in auxes.iter().enumerate() {
            // A coordinated subject is plural: "has" cannot follow it.
            if si == 1 && *aux == VerbSg {
                continue;
            }
            for (ci, comp) in complements.iter().enumerate() {
                let head = |modal: bool| {
                    let mut v = subj();
                    if modal {
                        v.push(r(Auxiliary));
                    }
                    v.extend([r(aux.clone()), Slot::opt(Adverb), r(VerbPast)]);
                    v.extend(comp.iter().cloned());
                    v
                };
                lexicon.add_pattern_with_purpose(
                    &format!("perf_st_{si}{ai}{ci}"), head(false), PatternPurpose::Sentence);
                // A modal takes the BASE "have" (VerbPl), never has/had.
                if *aux == VerbPl {
                    lexicon.add_pattern_with_purpose(
                        &format!("perf_st_modal_{si}{ci}"), head(true), PatternPurpose::Sentence);
                }
            }
        }
    }
}
