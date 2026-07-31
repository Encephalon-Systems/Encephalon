// patterns/clause_coordination.rs - Coordinated independent clauses.
//
// English freely joins two independent clauses with a coordinating conjunction
// ("..., and ...", "... but ...", "... so ..."). The progressive case already
// validated via other modules, but past-tense and passive clauses had no
// coordination frame, so sentences like
//   "A porcupine injured the lion, and the porcupine escaped."
//   "The lion was injured by a porcupine, and the porcupine escaped."
// were rejected even though each half is independently well-formed.
//
// This module crosses a curated set of finite independent-clause skeletons with
// a conjunction and a second clause. Commas are stripped before matching, so a
// single Conjunction slot covers both "X and Y" and "X, and Y". Subject-verb
// agreement on the first clause is still enforced centrally by the matcher; the
// clause shapes here are number-agnostic (past/passive carry no number, the
// be-verb in the progressive/copular shapes is agreement-checked centrally).
//
// Runs before clause_expansion, which tops the catalogue up to its target, so
// these additions do not change the final pattern count.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // Finite independent-clause skeletons. Each is a complete grammatical clause
    // on its own; they serve as both the left and right side of a coordination.
    let clauses: Vec<(&str, Vec<Slot>)> = vec![
        // past intransitive: "the porcupine escaped"
        ("past_intr", vec![r(Determiner), r(NounSg), r(VerbPast)]),
        // past transitive: "a porcupine injured the lion"
        ("past_tr", vec![r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg)]),
        // passive: "the lion was injured by a porcupine"
        ("passive", vec![r(Determiner), r(NounSg), r(VerbBe), r(VerbPast),
                          r(Preposition), r(Determiner), r(NounSg)]),
        // progressive intransitive: "the cat is running"
        ("prog_intr", vec![r(Determiner), r(NounSg), r(VerbBe), r(VerbIng)]),
        // progressive transitive: "the dog is chasing the cat"
        ("prog_tr", vec![r(Determiner), r(NounSg), r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)]),
        // copular adjective: "the dog is happy"
        ("cop_adj", vec![r(Determiner), r(NounSg), r(VerbBe), r(Adjective)]),
    ];

    for (lname, left) in &clauses {
        for (rname, right) in &clauses {
            let mut slots = left.clone();
            slots.push(r(Conjunction));
            slots.extend(right.iter().cloned());
            lexicon.add_pattern_with_purpose(
                &format!("coord_clause_{}_{}", lname, rname),
                slots,
                PatternPurpose::Sentence,
            );
        }
    }
}
