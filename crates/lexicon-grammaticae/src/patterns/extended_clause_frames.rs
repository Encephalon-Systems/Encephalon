// patterns/extended_clause_frames.rs - Eleventh-wave clause frames, FACTORED.
//
// This module used to enumerate its noun phrases: a table of nine subject
// shapes, hand-split into singular and plural so each could be paired with the
// verb form it licenses, crossed against every predicate and then against three
// levels of trailing adjunct. 920 patterns describing far fewer constructions.
//
// It now states the constructions and lets `Slot::sub(Category::NounPhrase)`
// stand for the realizations. `patterns/noun_phrase.rs` registers those once.
//
// TWO THINGS MADE THIS POSSIBLE, and neither is a pattern change:
//
//   * `Lexicon::flattenings` hands the matcher's agreement walk the FLATTENED
//     analysis of a composed match, so a subject inside a sub-span is finally
//     visible to it. Before that, "the dogs sees the man" would have matched a
//     composed frame — which is exactly why the subject tables were hand-split
//     by number in the first place. The split is now the walk's job, so ONE
//     frame covers every subject and the disagreeing combinations are refused.
//   * `Lexicon::expand_for_generation` gives the generated-corpus ratchet a
//     concrete realization to instantiate, since generation has no words to
//     choose an analysis from.
//
// The object positions are factored the same way, so "ate an apple", "ate the
// apples" and "ate a red apple" are one frame rather than three.
//
// What is NOT factored: predicate shapes that are not noun phrases (adverb
// stacking, copular complements, modal chains). Those are the constructions
// themselves — the thing this module is for — and collapsing them would lose
// grammar rather than enumeration.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

/// A noun phrase, whatever its realization.
fn np() -> Slot {
    Slot::sub(Category::NounPhrase)
}

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- predicates, parameterised by the finite verb form ----------------
    // Number-independent forms (VerbPast) and present forms (VerbSg/VerbPl) use
    // the same shapes; the matcher decides which subjects each licenses.
    let pred_lex = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                       // walked
            vec![r(v.clone()), r(Adverb)],                            // walked slowly
            vec![r(v.clone()), r(Adverb), r(Adverb)],                 // walked very slowly
            vec![r(v.clone()), np()],                                 // ate an apple / the apples / a red apple
            vec![r(v.clone()), r(Preposition), np()],                 // looked at the sky
            vec![r(v.clone()), r(PronounObj), np()],                  // gave him a book
            vec![r(v.clone()), np(), r(Preposition), np()],           // ate an apple in the kitchen
            vec![r(v.clone()), r(Adverb), r(Preposition), np()],      // walked quickly to the park
            vec![r(v.clone()), r(PronounObj)],                        // saw him
        ]
    };

    // ---- copular / progressive predicates (number-independent) ------------
    let pred_be: Vec<Vec<Slot>> = vec![
        vec![r(VerbBe), np(), r(Preposition), np()],            // is a friend of the family
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)], // is happy and calm
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],             // is helping him
        vec![r(VerbBe), r(VerbIng), np()],                      // is reading books
        vec![r(VerbBe), np()],                                  // is the first winner
        vec![r(VerbBe), r(Adverb), r(VerbIng)],                 // is quietly working
        vec![r(VerbBe), r(Preposition), np()],                  // is among friends
    ];

    // ---- modal predicates (number-independent) ---------------------------
    let pred_modal: Vec<Vec<Slot>> = vec![
        vec![r(Auxiliary), r(VerbPl), r(PronounObj)],           // can see him
        vec![r(Auxiliary), r(VerbPl), np()],                    // can read a good book / books
        vec![r(Auxiliary), r(VerbBe), r(Adverb), r(Adjective)], // can be very happy
        vec![r(Auxiliary), r(VerbPl), r(PronounObj), np()],     // can give him a book
        vec![r(Auxiliary), r(VerbPl), r(Adverb), r(Adverb)],    // can run very quickly
        vec![r(Auxiliary), r(VerbBe), r(Preposition), np()],    // can be in the house
        vec![r(Auxiliary), r(VerbPl), np(), r(Preposition), np()], // can read a book in the park
    ];

    // ---- one subject, every predicate ------------------------------------
    // The subject is a single composed slot. Its NINE former realizations are
    // now the sub-pattern inventory, and the agreement walk — not this table —
    // decides which of them a given verb form accepts.
    let mut base: Vec<Vec<Slot>> = Vec::new();
    let mut push = |preds: Vec<Vec<Slot>>| {
        for pred in preds {
            let mut slots = vec![np()];
            slots.extend(pred);
            base.push(slots);
        }
    };
    push(pred_lex(VerbPast));
    push(pred_lex(VerbSg));
    push(pred_lex(VerbPl));
    push(pred_be);
    push(pred_modal);

    // Trailing prepositional-phrase adjuncts: none, or up to two stacked.
    let mut candidates: Vec<Vec<Slot>> = Vec::new();
    for adjunct_pps in 0..=2 {
        for clause in &base {
            let mut slots = clause.clone();
            for _ in 0..adjunct_pps {
                slots.push(r(Preposition));
                slots.push(np());
            }
            candidates.push(slots);
        }
    }

    let s = PatternPurpose::Sentence;
    for (i, cand) in candidates.into_iter().enumerate() {
        lexicon.add_pattern_with_purpose(&format!("ecf_{:04}", i), cand, s.clone());
    }
}
