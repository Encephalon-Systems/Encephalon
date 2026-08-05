// patterns/clause_frames_extended3.rs - Thirteenth-wave systematic clause frames.
//
// A third systematic generator, in the spirit of `extended_clause_frames`
// (eleventh wave) and `clause_frames_extended2` (twelfth wave). Where the
// twelfth wave concentrated on a fixed predicate catalogue with optional
// fronted adverb and trailing bare prepositional phrases, this wave closes a
// distinct set of *post-verbal* gaps that the earlier waves never enumerated:
//
//   - a manner/degree adverb AFTER a full object  ("ate the apple quickly"),
//   - prepositional phrases whose noun carries a modifier ("in the big house")
//     or is plural ("among the houses") -- earlier PPs were always "P Det Nsg",
//   - numeral + adjective object noun phrases     ("ate three big apples"),
//   - determiner + numeral object noun phrases    ("ate the three apples"),
//   - objects followed by a modifier-bearing PP   ("ate an apple in the big
//     kitchen").
//
// Every frame is grammatical by construction, following the same discipline as
// the previous waves:
//   - each subject is a well-formed NP whose head fixes its number,
//   - number-independent predicates (VerbPast / VerbBe / Auxiliary) pair with
//     any subject; present finite predicates are paired with the agreeing form
//     (VerbSg for singular subjects, VerbPl for plural / pronoun subjects),
//   - a single optional fronted adverb and trailing PPs are sentence adjuncts,
//     valid before / after any clause.
// Subject-verb agreement is still enforced centrally by the matcher, so an
// agreement-violating sentence never validates regardless of these frames.
//
// The post-verbal shapes here were verified to validate end-to-end (a concrete
// sentence built from each shape passes the validator once the pattern is
// loaded) across singular, plural and pronoun subjects.

use crate::lexicon::{Category, Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- singular subject noun phrases (head is singular) ----
    // ---- the subject: ONE composed slot ----------------------------------
    //
    // Two hand-split tables — singular shapes and plural shapes — used to be
    // crossed against every predicate, the split existing only so each subject
    // met the verb form it licenses. The matcher's agreement walk now reaches
    // inside a composed noun phrase (`Lexicon::flattenings`), so that is its
    // job, and the shapes live once in `patterns/noun_phrase.rs`.
    let np = || Slot::sub(Category::NounPhrase);


    // Modifier-bearing / plural prepositional phrases -- the post-verbal shapes
    // the earlier waves never produced.
    let pp_adj: Vec<Slot> = vec![r(Preposition), np()]; // in the big house
    let pp_pl: Vec<Slot>  = vec![r(Preposition), np()];               // among the houses

    // ---- number-independent predicates (pair with any subject) ----
    // Past-tense finite verb shapes, all with NEW post-verbal material.
    let mut pred_ni: Vec<Vec<Slot>> = vec![
        // adverb after a full object
        vec![r(VerbPast), np(), r(Adverb)],                  // ate the apple quickly
        vec![r(VerbPast), np(), r(Adverb), r(Adverb)],       // ate the apple very quickly
        vec![r(VerbPast), np(), r(Adverb)],                                 // ate apples quickly
        vec![r(VerbPast), np(), r(Adverb)],    // ate a red apple quickly
        vec![r(VerbPast), r(PronounObj), r(Adverb)],                            // saw him quickly
        // numeral / determiner+numeral / numeral+adjective objects
        vec![r(VerbPast), np()],                                // ate three apples
        vec![r(VerbPast), r(Number), np()],                  // ate three big apples
        vec![r(VerbPast), np()],                 // ate the three apples
        // object + modifier-bearing PP
        vec![r(VerbPast), np(), r(Preposition), np()], // ate an apple in the big kitchen
        vec![r(VerbPast), np(), r(Preposition), np()], // ate a red apple in the kitchen
        // PP whose noun carries a modifier / is plural (no object)
        vec![r(VerbPast), r(Preposition), np()], // walked in the big house
        vec![r(VerbPast), r(Preposition), np()],            // walked among the houses
        vec![r(VerbPast), r(Adverb), r(Preposition), np()], // walked quickly to the big park
        // ditransitive with modifier-bearing second object
        vec![r(VerbPast), r(PronounObj), np()], // gave him a red book
        vec![r(VerbPast), r(PronounObj), np()],                // gave him three books
    ];

    // Copular / progressive BE shapes with new post-verbal material.
    pred_ni.extend(vec![
        vec![r(VerbBe), r(Preposition), np()], // is in the big house
        vec![r(VerbBe), r(Preposition), np()],              // is among friends/houses
        vec![r(VerbBe), r(Adverb), r(Adjective)],                              // is very happy
        vec![r(VerbBe), r(Adjective), r(Preposition), np()], // is happy in the big house
        vec![r(VerbBe), r(VerbIng), np()],    // is reading a big book
        vec![r(VerbBe), r(VerbIng), np()],                     // is reading three books
        vec![r(VerbBe), r(VerbIng), r(Preposition), np()],  // is working in the house
        vec![r(VerbBe), r(VerbIng), np(), r(Adverb)],       // is reading a book quietly
        vec![r(VerbBe), np(), r(Preposition), np()], // is a man in the house
    ]);

    // Modal (Auxiliary + base / be) shapes with new post-verbal material.
    pred_ni.extend(vec![
        vec![r(Auxiliary), r(VerbPl), np(), r(Adverb)],     // can eat the apple quickly
        vec![r(Auxiliary), r(VerbPl), r(Number), np()],      // can eat three big apples
        vec![r(Auxiliary), r(VerbPl), r(Preposition), np()], // can walk in the big house
        vec![r(Auxiliary), r(VerbPl), r(Preposition), np()], // can walk among the houses
        vec![r(Auxiliary), r(VerbBe), r(Preposition), np()], // can be in the big house
        vec![r(Auxiliary), r(VerbBe), r(VerbIng), np()], // can be reading a big book
        vec![r(Auxiliary), r(VerbPl), r(PronounObj), np()], // can give him a red book
    ]);

    // ---- present finite predicates, parameterised by verb form ----
    // The same NEW post-verbal shapes as the past-tense set above.
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone()), np(), r(Adverb)],                  // eats the apple quickly
            vec![r(v.clone()), np(), r(Adverb), r(Adverb)],       // eats the apple very quickly
            vec![r(v.clone()), np(), r(Adverb)],                                 // eats apples quickly
            vec![r(v.clone()), np(), r(Adverb)],    // eats a red apple quickly
            vec![r(v.clone()), r(PronounObj), r(Adverb)],                            // sees him quickly
            vec![r(v.clone()), np()],                                // eats three apples
            vec![r(v.clone()), r(Number), np()],                  // eats three big apples
            vec![r(v.clone()), np()],                 // eats the three apples
            vec![r(v.clone()), np(), r(Preposition), np()], // eats an apple in the big kitchen
            vec![r(v.clone()), r(Preposition), np()], // walks in the big house
            vec![r(v.clone()), r(Preposition), np()],            // walks among the houses
            vec![r(v.clone()), r(PronounObj), np()], // gives him a red book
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
    //   - an optional fronted adverb ("quickly the boy ate the apple"),
    //   - a trailing prepositional-phrase adjunct drawn from the modifier-
    //     bearing / plural PP shapes introduced by this wave (zero, one, or two
    //     stacked PPs -- all sentence-final adjuncts, valid after any clause).
    let mut two_adj: Vec<Slot> = pp_adj.clone();
    two_adj.extend(pp_pl.iter().cloned());                    // in the big house among the houses
    let pp_bare: Vec<Slot> = vec![r(Preposition), np()]; // in the house
    let trailing_suffixes: Vec<Vec<Slot>> = vec![
        vec![],                 // no trailing PP
        pp_bare,                // + in the house
        pp_adj.clone(),         // + in the big house
        pp_pl.clone(),          // + among the houses
        two_adj,                // + two stacked PPs
    ];
    let mut candidates: Vec<Vec<Slot>> = Vec::new();
    for lead_adv in [false, true] {
        for suffix in &trailing_suffixes {
            for clause in &base {
                let mut slots: Vec<Slot> = Vec::new();
                if lead_adv {
                    slots.push(r(Adverb));
                }
                slots.extend(clause.iter().cloned());
                slots.extend(suffix.iter().cloned());
                candidates.push(slots);
            }
        }
    }

    let s = PatternPurpose::Sentence;
    for (i, cand) in candidates.into_iter().enumerate() {
        lexicon.add_pattern_with_purpose(&format!("cf3_{:05}", i), cand, s.clone());
    }
}
