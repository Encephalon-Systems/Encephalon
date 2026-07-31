// patterns/advanced/multi_clause.rs - systematic two-clause sentence frames.
//
// Crosses a set of well-formed independent clauses with a set of clause
// combiners to cover complex sentences the single-clause catalogue misses:
//   - two-clause coordination / conjunctive subordination  ("X slept, and Y
//     ran." / "X left because Y was cold.")    -> clause CONJ clause
//   - two-clause trailing adverbial subordination ("X slept after Y ran.")
//                                                -> clause PREP clause
//   - three-clause polysyndetic chains  ("X ran and Y walked and Z sat.")
//                                                -> clause CONJ clause CONJ clause
//     (the comma-serial form "X, Y, and Z" is asyndetic between the first two
//     clauses, which the matcher refuses; only the repeated-"and" form works.)
//
// Predicates are restricted to number-neutral shapes (past tense + the
// number-independent VerbBe frames) so subject-verb agreement is never
// spuriously violated; the matcher still enforces agreement centrally.
//
// Three things are intentionally NOT generated because the matcher rejects them
// downstream regardless of the pattern (they need engine/tagger changes, not
// more patterns):
//   - leading adverbial subordination ("After X slept, Y ran.") — the
//     agreement-walk reads the fronted "After the dog" as a prepositional
//     phrase, leaving the first verb subjectless;
//   - asyndetic chains ("X slept, Y ran, and Z flew.") — two adjacent clauses
//     with no overt conjunction between them are not accepted;
//   - present-perfect clauses ("has slept") — there is no dedicated perfect-
//     auxiliary tag, so [VerbSg, VerbPast] is too broad (it also spans nonsense
//     like "eats slept"), which the matcher rightly refuses.
//
// Signatures already present in the catalogue (e.g. simple "and" coordination
// from clause_coordination) are skipped, so every frame added here is genuinely
// new. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use std::collections::HashSet;
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- independent clauses = subject x predicate ----
    let subjects: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],   // the dog
        vec![r(Determiner), r(NounPl)],   // the dogs
        vec![r(PronounSubj)],             // he / she / they
    ];
    // Number-neutral predicates only (past tense + VerbBe frames).
    let predicates: Vec<Vec<Slot>> = vec![
        vec![r(VerbPast)],                                    // slept
        vec![r(VerbPast), r(Determiner), r(NounSg)],          // chased the cat
        vec![r(VerbPast), r(Preposition)],                    // walked in
        vec![r(VerbPast), r(Adverb)],                         // sat down
        vec![r(VerbPast), r(PronounObj)],                     // chased him
        vec![r(VerbPast), r(PronounSubj)],                    // chased it
        vec![r(VerbBe), r(VerbIng)],                          // was running
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)],// was chasing the cat
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],           // was chasing him
        vec![r(VerbBe), r(VerbIng), r(PronounSubj)],          // was chasing it
        vec![r(VerbBe), r(Adjective)],                        // was cold
    ];

    let mut clauses: Vec<Vec<Slot>> = Vec::new();
    for subj in &subjects {
        for pred in &predicates {
            let mut c = subj.clone();
            c.extend(pred.iter().cloned());
            clauses.push(c);
        }
    }

    // A smaller, simple-clause pool for three-clause chains (keeps the cube
    // bounded). Each is a verified-valid standalone clause.
    let chain_pool: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg), r(VerbPast)],            // the dog slept
        vec![r(Determiner), r(NounPl), r(VerbPast)],            // the dogs slept
        vec![r(PronounSubj), r(VerbPast)],                     // he slept
        vec![r(Determiner), r(NounSg), r(VerbBe), r(VerbIng)],  // the dog was running
        vec![r(PronounSubj), r(VerbBe), r(VerbIng)],           // he was running
        vec![r(Determiner), r(NounSg), r(VerbBe), r(Adjective)],// the dog was cold
    ];

    // Signatures already in the catalogue, so we only add genuinely new frames.
    let mut seen: HashSet<Vec<WordType>> = lexicon
        .patterns
        .iter()
        .map(|p| p.slots.iter().map(|s| s.word_type.clone()).collect())
        .collect();

    let s = PatternPurpose::Sentence;
    let mut n = 0usize;
    let emit = |lexicon: &mut Lexicon, seen: &mut HashSet<Vec<WordType>>, slots: Vec<Slot>, n: &mut usize| {
        let sig: Vec<WordType> = slots.iter().map(|s| s.word_type.clone()).collect();
        if seen.insert(sig) {
            // Prefix `mc_` (multi-clause); deliberately NOT `adv_`, which the
            // catalogue already uses for single adverbial-clause patterns.
            lexicon.add_pattern_with_purpose(&format!("mc_{:04}", *n), slots, s.clone());
            *n += 1;
        }
    };

    for ci in &clauses {
        for cj in &clauses {
            // clause CONJ clause   ("X slept, and Y ran." / "X left because Y was cold.")
            let mut coord = ci.clone();
            coord.push(r(Conjunction));
            coord.extend(cj.iter().cloned());
            emit(lexicon, &mut seen, coord, &mut n);

            // NOTE: a "clause PREP clause" family is deliberately NOT emitted.
            // The slot system is POS-only, so `r(Preposition)` would match ANY
            // preposition between two clauses and validate ungrammatical strings
            // ("the dog slept by the cat ran", "survivors bisected it by they are
            // embodying"). A preposition takes a noun-phrase object, not a finite
            // clause; only true subordinators ("after"/"before"/"until"/…) do, and
            // those are handled precisely (by word) by the validator's
            // trailing-subordination split via its SUBORDINATORS list.
        }
    }

    // Three-clause polysyndetic chains: clause CONJ clause CONJ clause
    // ("He ran and she walked and they sat.").
    for ci in &chain_pool {
        for cj in &chain_pool {
            for ck in &chain_pool {
                let mut chain = ci.clone();
                chain.push(r(Conjunction));
                chain.extend(cj.iter().cloned());
                chain.push(r(Conjunction));
                chain.extend(ck.iter().cloned());
                emit(lexicon, &mut seen, chain, &mut n);
            }
        }
    }
}
