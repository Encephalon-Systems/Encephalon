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

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- singular subject noun phrases (head is singular) ----
    // ---- the subject: ONE composed slot ----------------------------------
    //
    // This used to be two hand-split tables — six singular shapes, eight
    // plural — crossed against the predicates, with the split existing only so
    // each subject met the verb form it licenses. The matcher's agreement walk
    // now reaches inside a composed noun phrase (`Lexicon::flattenings`), so
    // the split is its job and the fourteen shapes live once in
    // `patterns/noun_phrase.rs`.
    let np = || Slot::sub(Category::NounPhrase);

    // ---- number-independent predicates (pair with any subject) ----
    let pred_ni: Vec<Vec<Slot>> = vec![
        // past-tense finite verb
        vec![r(VerbPast)],                                               // walked
        vec![r(VerbPast), r(Adverb)],                                    // walked slowly
        vec![r(VerbPast), r(Adverb), r(Adverb)],                         // walked very slowly
        vec![r(VerbPast), np()],                     // ate an apple
        vec![r(VerbPast), np()],                     // ate the apples
        vec![r(VerbPast), np()],                                    // ate apples
        vec![r(VerbPast), np()],       // ate a red apple
        vec![r(VerbPast), np()], // ate a big red apple
        vec![r(VerbPast), r(Preposition), np()],     // looked at the sky
        vec![r(VerbPast), r(PronounObj), np()],      // gave him a book
        vec![r(VerbPast), r(PronounObj)],                               // saw him
        vec![r(VerbPast), r(PronounObj), r(Preposition), np()], // saw him in the house
        vec![r(VerbPast), np(), r(Preposition), np()], // ate an apple in the kitchen
        vec![r(VerbPast), r(Adverb), r(Preposition), np()], // walked quickly to the park
        // copular / progressive BE
        vec![r(VerbBe), r(Adjective)],                                   // is happy
        vec![r(VerbBe), np()],                       // is a doctor
        vec![r(VerbBe), np()],         // is a happy doctor
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],     // is happy and calm
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],                     // is helping him
        vec![r(VerbBe), r(VerbIng), np()],                         // is reading books
        vec![r(VerbBe), r(VerbIng), np()],          // is reading a book
        vec![r(VerbBe), r(Adverb), r(VerbIng)],                        // is quietly working
        vec![r(VerbBe), np()], // is a big red ball
        vec![r(VerbBe), r(Preposition), np()],                    // is among friends
        vec![r(VerbBe), r(Preposition), np()],     // is in the house
        vec![r(VerbBe), r(Adjective), r(Preposition), np()], // is happy in the house
        // modal + base / be
        vec![r(Auxiliary), r(VerbPl)],                                  // can read
        vec![r(Auxiliary), r(VerbPl), r(PronounObj)],                  // can see him
        vec![r(Auxiliary), r(VerbPl), np()], // can read a good book
        vec![r(Auxiliary), r(VerbPl), np()],                      // can read books
        vec![r(Auxiliary), r(VerbBe), r(Adverb), r(Adjective)],        // can be very happy
        vec![r(Auxiliary), r(VerbPl), r(PronounObj), np()], // can give him a book
        vec![r(Auxiliary), r(VerbPl), r(Adverb), r(Adverb)],           // can run very quickly
        vec![r(Auxiliary), r(VerbBe), r(Preposition), np()], // can be in the house
        vec![r(Auxiliary), r(VerbBe), r(VerbIng)],                     // can be working
        vec![r(Auxiliary), r(VerbBe), r(VerbIng), np()], // can be reading a book
        vec![r(Auxiliary), r(VerbBe), np()],       // can be a doctor
        vec![r(Auxiliary), r(VerbBe), r(Adjective)],                   // can be happy
    ];

    // ---- present finite predicates, parameterised by verb form ----
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                              // runs
            vec![r(v.clone()), r(Adverb)],                                   // runs quickly
            vec![r(v.clone()), r(Adverb), r(Adverb)],                        // runs very quickly
            vec![r(v.clone()), np()],                    // eats an apple
            vec![r(v.clone()), np()],                    // eats the apples
            vec![r(v.clone()), np()],                                   // eats apples
            vec![r(v.clone()), np()],      // eats a red apple
            vec![r(v.clone()), np()], // eats a big red apple
            vec![r(v.clone()), r(Preposition), np()],    // looks at the sky
            vec![r(v.clone()), r(PronounObj), np()],     // gives him a book
            vec![r(v.clone()), r(PronounObj)],                              // sees him
            vec![r(v.clone()), r(PronounObj), r(Preposition), np()], // sees him in the house
            vec![r(v.clone()), np(), r(Preposition), np()], // eats an apple in the kitchen
            vec![r(v.clone()), r(Adverb), r(Preposition), np()], // runs quickly to the park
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

    push_cross(&mut base, &[vec![np()]], &pred_ni);
    push_cross(&mut base, &[vec![np()]], &pred_present(VerbSg));
    push_cross(&mut base, &[vec![np()]], &pred_present(VerbPl));

    // Expand each base clause along two adjunct dimensions:
    //   - an optional fronted adverb ("quickly the boy walked"),
    //   - zero to two trailing prepositional-phrase adjuncts.
    let pp: Vec<Slot> = vec![r(Preposition), np()];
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
