// patterns/extended_clause_frames.rs - Eleventh-wave systematic clause frames.
//
// Broadens coverage with grammatical sentence skeletons that the original
// `clause_expansion` generator deliberately left out. It is built entirely from
// ingredients that generator never used — past-tense finite verbs (VerbPast),
// subject pronouns (I/you/we/they), possessive subjects (the dog's owner),
// numeral and ordinal subjects (three dogs / the first dog) — so every frame
// here is guaranteed structurally distinct from the `clx_*` set.
//
// As with clause_expansion, every combination is grammatical by construction:
//   - each subject is a well-formed NP whose head fixes its number,
//   - VerbPast / VerbBe / Auxiliary predicates are number-independent and pair
//     with any subject; present finite verbs are paired with the agreeing form
//     (VerbSg for singular subjects, VerbPl for plural / pronoun subjects),
//   - trailing prepositional phrases are sentence-final adjuncts, valid after
//     any predicate.
// Subject-verb agreement is still enforced centrally by the matcher, so an
// agreement-violating sentence never validates regardless of these frames.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- new singular subject noun phrases (head is singular) ----
    let subj_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(Ordinal), r(NounSg)],                       // the first dog
        vec![r(Determiner), r(NounSg), r(Apostrophe), r(NounSg)],         // the dog's owner
        vec![r(Determiner), r(NounSg), r(Apostrophe), r(Adjective), r(NounSg)], // the dog's big house
        vec![r(Determiner), r(Adjective), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the big dog in the house
    ];

    // ---- new plural subject noun phrases (head / pronoun is plural) ----
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],                                             // they / we / I / you
        vec![r(Determiner), r(Number), r(NounPl)],                        // the three dogs
        vec![r(Number), r(NounPl)],                                       // three dogs
        vec![r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg)], // the dogs in the house
        vec![r(Adjective), r(Adjective), r(NounPl)],                      // big red dogs
    ];

    let subj_all: Vec<Vec<Slot>> =
        subj_sg.iter().chain(subj_pl.iter()).cloned().collect();

    // ---- number-independent predicates: past-tense finite verbs ----
    let pred_past = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                              // walked
            vec![r(v.clone()), r(Adverb)],                                   // walked slowly
            vec![r(v.clone()), r(Adverb), r(Adverb)],                        // walked very slowly
            vec![r(v.clone()), r(Determiner), r(NounSg)],                    // ate an apple
            vec![r(v.clone()), r(Determiner), r(NounPl)],                    // ate the apples
            vec![r(v.clone()), r(NounPl)],                                   // ate apples
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg)],      // ate a red apple
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounSg)],    // looked at the sky
            vec![r(v.clone()), r(PronounObj), r(Determiner), r(NounSg)],     // gave him a book
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // ate an apple in the kitchen
            vec![r(v.clone()), r(Adverb), r(Preposition), r(Determiner), r(NounSg)], // walked quickly to the park
            vec![r(v.clone()), r(PronounObj)],                              // saw him
        ]
    };

    // ---- new copular / progressive predicates (number-independent) ----
    let pred_be: Vec<Vec<Slot>> = vec![
        vec![r(VerbBe), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // is a friend of the family
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],      // is happy and calm
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],                      // is helping him
        vec![r(VerbBe), r(VerbIng), r(NounPl)],                          // is reading books
        vec![r(VerbBe), r(Determiner), r(Ordinal), r(NounSg)],           // is the first winner
        vec![r(VerbBe), r(Adverb), r(VerbIng)],                         // is quietly working
        vec![r(VerbBe), r(Determiner), r(Adjective), r(Adjective), r(NounSg)], // is a big red ball
        vec![r(VerbBe), r(Preposition), r(NounPl)],                     // is among friends
    ];

    // ---- new modal predicates (number-independent) ----
    let pred_modal: Vec<Vec<Slot>> = vec![
        vec![r(Auxiliary), r(VerbPl), r(PronounObj)],                   // can see him
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(Adjective), r(NounSg)], // can read a good book
        vec![r(Auxiliary), r(VerbPl), r(NounPl)],                       // can read books
        vec![r(Auxiliary), r(VerbBe), r(Adverb), r(Adjective)],         // can be very happy
        vec![r(Auxiliary), r(VerbPl), r(PronounObj), r(Determiner), r(NounSg)], // can give him a book
        vec![r(Auxiliary), r(VerbPl), r(Adverb), r(Adverb)],            // can run very quickly
        vec![r(Auxiliary), r(VerbBe), r(Preposition), r(Determiner), r(NounSg)], // can be in the house
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // can read a book in the park
    ];

    // ---- present finite predicates, parameterised by verb form ----
    let pred_lex = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                              // runs
            vec![r(v.clone()), r(Adverb)],                                   // runs quickly
            vec![r(v.clone()), r(Adverb), r(Adverb)],                        // runs very quickly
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

    push_cross(&mut base, &subj_all, &pred_past(VerbPast));
    push_cross(&mut base, &subj_all, &pred_be);
    push_cross(&mut base, &subj_all, &pred_modal);
    push_cross(&mut base, &subj_sg, &pred_lex(VerbSg));
    push_cross(&mut base, &subj_pl, &pred_lex(VerbPl));

    // Trailing prepositional-phrase adjuncts: none, or up to two stacked PPs.
    let pp: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];
    let mut candidates: Vec<Vec<Slot>> = Vec::new();
    for adjunct_pps in 0..=2 {
        for clause in &base {
            let mut slots = clause.clone();
            for _ in 0..adjunct_pps {
                slots.extend(pp.iter().cloned());
            }
            candidates.push(slots);
        }
    }

    let s = PatternPurpose::Sentence;
    for (i, cand) in candidates.into_iter().enumerate() {
        lexicon.add_pattern_with_purpose(&format!("ecf_{:04}", i), cand, s.clone());
    }
}
