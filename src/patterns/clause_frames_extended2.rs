// patterns/clause_frames_extended2.rs - Twelfth-wave systematic clause frames.
//
// A second systematic generator in the spirit of `extended_clause_frames`,
// broadening coverage with more subject noun phrases, a larger catalogue of
// predicates, an optional fronted manner/temporal adverb, and trailing
// prepositional-phrase adjuncts. Like the eleventh wave, every frame is
// grammatical by construction:
//   - each subject is a well-formed NP whose head fixes its number,
//   - number-independent predicates (VerbPast / VerbBe / Auxiliary) pair with
//     any subject; present finite predicates are paired with the agreeing form
//     (VerbSg for singular subjects, VerbPl for plural / pronoun subjects),
//   - a single fronted adverb and trailing PPs are sentence adjuncts, valid
//     before / after any clause.
// Subject-verb agreement is still enforced centrally by the matcher, so an
// agreement-violating sentence never validates regardless of these frames.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- singular subject noun phrases (head is singular) ----
    let subj_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],                                   // the boy
        vec![r(Determiner), r(Adjective), r(NounSg)],                     // the big boy
        vec![r(Determiner), r(Adjective), r(Adjective), r(NounSg)],       // the big red boy
        vec![r(Determiner), r(Ordinal), r(NounSg)],                       // the third boy
        vec![r(Determiner), r(NounSg), r(Apostrophe), r(NounSg)],         // the boy's friend
        vec![r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the boy in the house
    ];

    // ---- plural / pronoun subject noun phrases ----
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],                                             // they / we
        vec![r(Determiner), r(NounPl)],                                   // the men
        vec![r(Determiner), r(Adjective), r(NounPl)],                     // the big men
        vec![r(Number), r(NounPl)],                                       // three men
        vec![r(Determiner), r(Number), r(NounPl)],                        // the three men
        vec![r(Adjective), r(NounPl)],                                    // big men
        vec![r(NounPl)],                                                  // men
        vec![r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg)], // the men in the house
    ];

    let subj_all: Vec<Vec<Slot>> =
        subj_sg.iter().chain(subj_pl.iter()).cloned().collect();

    // ---- number-independent predicates (pair with any subject) ----
    let pred_ni: Vec<Vec<Slot>> = vec![
        // past-tense finite verb
        vec![r(VerbPast)],                                               // walked
        vec![r(VerbPast), r(Adverb)],                                    // walked slowly
        vec![r(VerbPast), r(Adverb), r(Adverb)],                         // walked very slowly
        vec![r(VerbPast), r(Determiner), r(NounSg)],                     // ate an apple
        vec![r(VerbPast), r(Determiner), r(NounPl)],                     // ate the apples
        vec![r(VerbPast), r(NounPl)],                                    // ate apples
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg)],       // ate a red apple
        vec![r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg)], // ate a big red apple
        vec![r(VerbPast), r(Preposition), r(Determiner), r(NounSg)],     // looked at the sky
        vec![r(VerbPast), r(PronounObj), r(Determiner), r(NounSg)],      // gave him a book
        vec![r(VerbPast), r(PronounObj)],                               // saw him
        vec![r(VerbPast), r(PronounObj), r(Preposition), r(Determiner), r(NounSg)], // saw him in the house
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // ate an apple in the kitchen
        vec![r(VerbPast), r(Adverb), r(Preposition), r(Determiner), r(NounSg)], // walked quickly to the park
        // copular / progressive BE
        vec![r(VerbBe), r(Adjective)],                                   // is happy
        vec![r(VerbBe), r(Determiner), r(NounSg)],                       // is a doctor
        vec![r(VerbBe), r(Determiner), r(Adjective), r(NounSg)],         // is a happy doctor
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],     // is happy and calm
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],                     // is helping him
        vec![r(VerbBe), r(VerbIng), r(NounPl)],                         // is reading books
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)],          // is reading a book
        vec![r(VerbBe), r(Adverb), r(VerbIng)],                        // is quietly working
        vec![r(VerbBe), r(Determiner), r(Adjective), r(Adjective), r(NounSg)], // is a big red ball
        vec![r(VerbBe), r(Preposition), r(NounPl)],                    // is among friends
        vec![r(VerbBe), r(Preposition), r(Determiner), r(NounSg)],     // is in the house
        vec![r(VerbBe), r(Adjective), r(Preposition), r(Determiner), r(NounSg)], // is happy in the house
        // modal + base / be
        vec![r(Auxiliary), r(VerbPl)],                                  // can read
        vec![r(Auxiliary), r(VerbPl), r(PronounObj)],                  // can see him
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(Adjective), r(NounSg)], // can read a good book
        vec![r(Auxiliary), r(VerbPl), r(NounPl)],                      // can read books
        vec![r(Auxiliary), r(VerbBe), r(Adverb), r(Adjective)],        // can be very happy
        vec![r(Auxiliary), r(VerbPl), r(PronounObj), r(Determiner), r(NounSg)], // can give him a book
        vec![r(Auxiliary), r(VerbPl), r(Adverb), r(Adverb)],           // can run very quickly
        vec![r(Auxiliary), r(VerbBe), r(Preposition), r(Determiner), r(NounSg)], // can be in the house
        vec![r(Auxiliary), r(VerbBe), r(VerbIng)],                     // can be working
        vec![r(Auxiliary), r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)], // can be reading a book
        vec![r(Auxiliary), r(VerbBe), r(Determiner), r(NounSg)],       // can be a doctor
        vec![r(Auxiliary), r(VerbBe), r(Adjective)],                   // can be happy
    ];

    // ---- present finite predicates, parameterised by verb form ----
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                              // runs
            vec![r(v.clone()), r(Adverb)],                                   // runs quickly
            vec![r(v.clone()), r(Adverb), r(Adverb)],                        // runs very quickly
            vec![r(v.clone()), r(Determiner), r(NounSg)],                    // eats an apple
            vec![r(v.clone()), r(Determiner), r(NounPl)],                    // eats the apples
            vec![r(v.clone()), r(NounPl)],                                   // eats apples
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg)],      // eats a red apple
            vec![r(v.clone()), r(Determiner), r(Adjective), r(Adjective), r(NounSg)], // eats a big red apple
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounSg)],    // looks at the sky
            vec![r(v.clone()), r(PronounObj), r(Determiner), r(NounSg)],     // gives him a book
            vec![r(v.clone()), r(PronounObj)],                              // sees him
            vec![r(v.clone()), r(PronounObj), r(Preposition), r(Determiner), r(NounSg)], // sees him in the house
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // eats an apple in the kitchen
            vec![r(v.clone()), r(Adverb), r(Preposition), r(Determiner), r(NounSg)], // runs quickly to the park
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

    push_cross(&mut base, &subj_all, &pred_ni);
    push_cross(&mut base, &subj_sg, &pred_present(VerbSg));
    push_cross(&mut base, &subj_pl, &pred_present(VerbPl));

    // Expand each base clause along two adjunct dimensions:
    //   - an optional fronted adverb ("quickly the boy walked"),
    //   - zero to two trailing prepositional-phrase adjuncts.
    let pp: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];
    let mut candidates: Vec<Vec<Slot>> = Vec::new();
    for lead_adv in [false, true] {
        for trailing_pps in 0..=2 {
            for clause in &base {
                let mut slots: Vec<Slot> = Vec::new();
                if lead_adv {
                    slots.push(r(Adverb));
                }
                slots.extend(clause.iter().cloned());
                for _ in 0..trailing_pps {
                    slots.extend(pp.iter().cloned());
                }
                candidates.push(slots);
            }
        }
    }

    let s = PatternPurpose::Sentence;
    for (i, cand) in candidates.into_iter().enumerate() {
        lexicon.add_pattern_with_purpose(&format!("cfx_{:05}", i), cand, s.clone());
    }
}
