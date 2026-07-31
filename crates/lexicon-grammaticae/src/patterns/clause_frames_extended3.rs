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
        vec![r(Adjective), r(NounSg)],                                    // (a) big boy -- bare, rare but well-formed
        vec![r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the boy in the house
    ];

    // ---- plural / pronoun subject noun phrases ----
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],                                             // they / we
        vec![r(Determiner), r(NounPl)],                                   // the men
        vec![r(Determiner), r(Adjective), r(NounPl)],                     // the big men
        vec![r(Determiner), r(Adjective), r(Adjective), r(NounPl)],       // the big red men
        vec![r(Number), r(NounPl)],                                       // three men
        vec![r(Determiner), r(Number), r(NounPl)],                        // the three men
        vec![r(Adjective), r(NounPl)],                                    // big men
        vec![r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg)], // the men in the house
    ];

    let subj_all: Vec<Vec<Slot>> =
        subj_sg.iter().chain(subj_pl.iter()).cloned().collect();

    // Modifier-bearing / plural prepositional phrases -- the post-verbal shapes
    // the earlier waves never produced.
    let pp_adj: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Adjective), r(NounSg)]; // in the big house
    let pp_pl: Vec<Slot>  = vec![r(Preposition), r(Determiner), r(NounPl)];               // among the houses

    // ---- number-independent predicates (pair with any subject) ----
    // Past-tense finite verb shapes, all with NEW post-verbal material.
    let mut pred_ni: Vec<Vec<Slot>> = vec![
        // adverb after a full object
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Adverb)],                  // ate the apple quickly
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Adverb), r(Adverb)],       // ate the apple very quickly
        vec![r(VerbPast), r(NounPl), r(Adverb)],                                 // ate apples quickly
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg), r(Adverb)],    // ate a red apple quickly
        vec![r(VerbPast), r(PronounObj), r(Adverb)],                            // saw him quickly
        // numeral / determiner+numeral / numeral+adjective objects
        vec![r(VerbPast), r(Number), r(NounPl)],                                // ate three apples
        vec![r(VerbPast), r(Number), r(Adjective), r(NounPl)],                  // ate three big apples
        vec![r(VerbPast), r(Determiner), r(Number), r(NounPl)],                 // ate the three apples
        // object + modifier-bearing PP
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // ate an apple in the big kitchen
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // ate a red apple in the kitchen
        // PP whose noun carries a modifier / is plural (no object)
        vec![r(VerbPast), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // walked in the big house
        vec![r(VerbPast), r(Preposition), r(Determiner), r(NounPl)],            // walked among the houses
        vec![r(VerbPast), r(Adverb), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // walked quickly to the big park
        // ditransitive with modifier-bearing second object
        vec![r(VerbPast), r(PronounObj), r(Determiner), r(Adjective), r(NounSg)], // gave him a red book
        vec![r(VerbPast), r(PronounObj), r(Number), r(NounPl)],                // gave him three books
    ];

    // Copular / progressive BE shapes with new post-verbal material.
    pred_ni.extend(vec![
        vec![r(VerbBe), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // is in the big house
        vec![r(VerbBe), r(Preposition), r(Determiner), r(NounPl)],              // is among friends/houses
        vec![r(VerbBe), r(Adverb), r(Adjective)],                              // is very happy
        vec![r(VerbBe), r(Adjective), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // is happy in the big house
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(Adjective), r(NounSg)],    // is reading a big book
        vec![r(VerbBe), r(VerbIng), r(Number), r(NounPl)],                     // is reading three books
        vec![r(VerbBe), r(VerbIng), r(Preposition), r(Determiner), r(NounSg)],  // is working in the house
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg), r(Adverb)],       // is reading a book quietly
        vec![r(VerbBe), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // is a man in the house
    ]);

    // Modal (Auxiliary + base / be) shapes with new post-verbal material.
    pred_ni.extend(vec![
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg), r(Adverb)],     // can eat the apple quickly
        vec![r(Auxiliary), r(VerbPl), r(Number), r(Adjective), r(NounPl)],      // can eat three big apples
        vec![r(Auxiliary), r(VerbPl), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // can walk in the big house
        vec![r(Auxiliary), r(VerbPl), r(Preposition), r(Determiner), r(NounPl)], // can walk among the houses
        vec![r(Auxiliary), r(VerbBe), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // can be in the big house
        vec![r(Auxiliary), r(VerbBe), r(VerbIng), r(Determiner), r(Adjective), r(NounSg)], // can be reading a big book
        vec![r(Auxiliary), r(VerbPl), r(PronounObj), r(Determiner), r(Adjective), r(NounSg)], // can give him a red book
    ]);

    // ---- present finite predicates, parameterised by verb form ----
    // The same NEW post-verbal shapes as the past-tense set above.
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Adverb)],                  // eats the apple quickly
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Adverb), r(Adverb)],       // eats the apple very quickly
            vec![r(v.clone()), r(NounPl), r(Adverb)],                                 // eats apples quickly
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg), r(Adverb)],    // eats a red apple quickly
            vec![r(v.clone()), r(PronounObj), r(Adverb)],                            // sees him quickly
            vec![r(v.clone()), r(Number), r(NounPl)],                                // eats three apples
            vec![r(v.clone()), r(Number), r(Adjective), r(NounPl)],                  // eats three big apples
            vec![r(v.clone()), r(Determiner), r(Number), r(NounPl)],                 // eats the three apples
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // eats an apple in the big kitchen
            vec![r(v.clone()), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // walks in the big house
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounPl)],            // walks among the houses
            vec![r(v.clone()), r(PronounObj), r(Determiner), r(Adjective), r(NounSg)], // gives him a red book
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
    //   - an optional fronted adverb ("quickly the boy ate the apple"),
    //   - a trailing prepositional-phrase adjunct drawn from the modifier-
    //     bearing / plural PP shapes introduced by this wave (zero, one, or two
    //     stacked PPs -- all sentence-final adjuncts, valid after any clause).
    let mut two_adj: Vec<Slot> = pp_adj.clone();
    two_adj.extend(pp_pl.iter().cloned());                    // in the big house among the houses
    let pp_bare: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)]; // in the house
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
