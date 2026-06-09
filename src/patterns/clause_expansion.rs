// patterns/clause_expansion.rs - Systematic clause frames to broaden coverage.
//
// Generates grammatical sentence skeletons by crossing a set of valid subject
// noun-phrase realizations with a set of valid predicates, then optionally
// appending one or two trailing prepositional-phrase adjuncts ("... in the
// house on the hill"). Every combination is grammatical by construction:
//   - each subject is a well-formed NP tagged for number,
//   - lexical predicates are paired with the matching finite verb form
//     (VerbSg for singular subjects, VerbPl for plural),
//   - copular/progressive (VerbBe) and modal (Auxiliary + base verb) predicates
//     are number-independent, so they pair with any subject,
//   - trailing PPs are sentence-final adjuncts, valid after any predicate.
//
// Subject-verb agreement is still enforced centrally by the matcher, so an
// agreement-violating sentence never validates regardless of these frames.
//
// This module runs LAST in init_patterns and tops the pattern count up to
// TARGET_PATTERN_COUNT, so the catalogue lands on a round number.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

/// The pattern catalogue is filled up to this many patterns.
const TARGET_PATTERN_COUNT: usize = 5000;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- valid subject noun phrases, by number ----
    let subj_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],                                  // the dog
        vec![r(Determiner), r(Adjective), r(NounSg)],                    // the big dog
        vec![r(PronounSg3)],                                             // he / she / it
        vec![r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the cat on the mat
        vec![r(Determiner), r(Adjective), r(Adjective), r(NounSg)],      // the big red dog
        vec![r(Determiner), r(NounSg), r(Preposition), r(NounPl)],       // the box of toys (sg head)
    ];
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounPl)],                                  // the dogs
        vec![r(Determiner), r(Adjective), r(NounPl)],                    // the big dogs
        vec![r(NounPl)],                                                 // dogs
        vec![r(Determiner), r(Adjective), r(Adjective), r(NounPl)],      // the big red dogs
        vec![r(Adjective), r(NounPl)],                                   // big dogs
    ];

    // ---- number-independent predicates (agreement via VerbBe / Auxiliary) ----
    let pred_be: Vec<Vec<Slot>> = vec![
        vec![r(VerbBe), r(Adjective)],                                   // is happy
        vec![r(VerbBe), r(Adverb), r(Adjective)],                        // is very happy
        vec![r(VerbBe), r(Determiner), r(NounSg)],                       // is a doctor
        vec![r(VerbBe), r(Determiner), r(Adjective), r(NounSg)],         // is a good doctor
        vec![r(VerbBe), r(Preposition), r(Determiner), r(NounSg)],       // is in the house
        vec![r(VerbBe), r(VerbIng)],                                     // is running
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)],           // is reading a book
        vec![r(VerbBe), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // is in the big house
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounPl)],           // is reading the books
        vec![r(VerbBe), r(Adjective), r(Preposition), r(Determiner), r(NounSg)], // is happy in the house
    ];
    let pred_modal: Vec<Vec<Slot>> = vec![
        vec![r(Auxiliary), r(VerbPl)],                                   // can swim
        vec![r(Auxiliary), r(VerbPl), r(Adverb)],                        // can swim quickly
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg)],         // can read a book
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounPl)],         // can read the books
        vec![r(Auxiliary), r(VerbBe), r(Adjective)],                     // can be happy
        vec![r(Auxiliary), r(VerbBe), r(VerbIng)],                       // will be running
        vec![r(Auxiliary), r(VerbPl), r(Preposition), r(Determiner), r(NounSg)], // can run in the park
        vec![r(Auxiliary), r(VerbBe), r(Determiner), r(NounSg)],         // can be a doctor
        vec![r(Auxiliary), r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)], // will be reading a book
    ];

    // ---- lexical predicates, parameterised by the finite verb form ----
    let pred_lex = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                              // runs
            vec![r(v.clone()), r(Adverb)],                                   // runs quickly
            vec![r(v.clone()), r(Determiner), r(NounSg)],                    // eats an apple
            vec![r(v.clone()), r(Determiner), r(NounPl)],                    // eats the apples
            vec![r(v.clone()), r(NounPl)],                                   // eats apples
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg)],      // eats a red apple
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounSg)],    // looks at the sky
            vec![r(v.clone()), r(PronounObj), r(Determiner), r(NounSg)],     // gives him a book
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // eats an apple in the kitchen
            vec![r(v.clone()), r(Adverb), r(Preposition), r(Determiner), r(NounSg)], // runs quickly to the park
            vec![r(v.clone()), r(PronounObj)],                              // sees him
        ]
    };

    // Build (subject, predicate) base clauses.
    let mut base: Vec<Vec<Slot>> = Vec::new();
    let push_cross = |base: &mut Vec<Vec<Slot>>, subjects: &[Vec<Slot>], preds: &[Vec<Slot>]| {
        for subj in subjects {
            for pred in preds {
                let mut slots = subj.clone();
                slots.extend(pred.iter().cloned());
                base.push(slots);
            }
        }
    };

    let subj_all: Vec<Vec<Slot>> =
        subj_sg.iter().chain(subj_pl.iter()).cloned().collect();
    push_cross(&mut base, &subj_all, &pred_be);
    push_cross(&mut base, &subj_all, &pred_modal);
    push_cross(&mut base, &subj_sg, &pred_lex(VerbSg));
    push_cross(&mut base, &subj_pl, &pred_lex(VerbPl));

    // Trailing prepositional-phrase adjuncts: none, or up to three stacked PPs
    // ("... in the house on the hill by the river") — all valid sentence-final
    // adjuncts. The upper bound also sizes the candidate pool comfortably above
    // the count needed to reach TARGET_PATTERN_COUNT.
    let pp: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];
    let mut candidates: Vec<Vec<Slot>> = Vec::new();
    for adjunct_pps in 0..=3 {
        for clause in &base {
            let mut slots = clause.clone();
            for _ in 0..adjunct_pps {
                slots.extend(pp.iter().cloned());
            }
            candidates.push(slots);
        }
    }

    // Top the catalogue up to the target. Stops early if the base count already
    // meets it; never overshoots.
    let s = PatternPurpose::Sentence;
    let mut i = 0usize;
    while lexicon.patterns.len() < TARGET_PATTERN_COUNT && i < candidates.len() {
        lexicon.add_pattern_with_purpose(&format!("clx_{:04}", i), candidates[i].clone(), s.clone());
        i += 1;
    }
}
