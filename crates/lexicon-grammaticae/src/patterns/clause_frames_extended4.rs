// patterns/clause_frames_extended4.rs - Fourteenth-wave systematic clause frames.
//
// A fourth systematic generator, in the spirit of `extended_clause_frames`
// (11th), `clause_frames_extended2` (12th) and `clause_frames_extended3` (13th).
// Those waves enumerated simple SVO clauses, fronted adverbs, trailing bare
// prepositional phrases, and post-verbal object/PP shapes. This wave closes a
// distinct set of *predicate-internal* and *clause-combining* gaps:
//
//   - infinitive (control) complements      ("wanted to eat the apple"),
//   - object complements                    ("painted the house red",
//                                            "called him a hero"),
//   - coordinated verb phrases              ("ate the apple and drank the milk"),
//   - passive with a by-agent              ("is loved by the boy"),
//   - modal + passive / modal + coordination ("can be broken",
//                                            "can eat and drink"),
//   - a trailing subordinate clause as an adjunct ("... because the boy left").
//
// Built with the same discipline as the previous waves: every subject is a
// well-formed NP whose head fixes its number; number-independent predicates
// (VerbPast / VerbBe / Auxiliary) pair with any subject, while present finite
// predicates are paired with the agreeing verb form (VerbSg for singular,
// VerbPl for plural / pronoun subjects). Subject-verb agreement is still
// enforced centrally by the matcher, so an agreement-violating sentence never
// validates regardless of these frames.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- singular subject noun phrases (head is singular) ----
    let subj_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],                              // the boy
        vec![r(Determiner), r(Adjective), r(NounSg)],                // the big boy
        vec![r(Determiner), r(Ordinal), r(NounSg)],                 // the first boy
        vec![r(Adjective), r(NounSg)],                              // big boy
        vec![r(PronounSg3)],                                        // he / she / it
        vec![r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the boy in the house
    ];

    // ---- plural / pronoun subject noun phrases ----
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],                                        // they / we
        vec![r(Determiner), r(NounPl)],                              // the men
        vec![r(Determiner), r(Adjective), r(NounPl)],               // the big men
        vec![r(Number), r(NounPl)],                                 // three men
        vec![r(Determiner), r(Number), r(NounPl)],                  // the three men
        vec![r(Adjective), r(NounPl)],                              // big men
        vec![r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg)], // the men in the house
    ];

    let subj_all: Vec<Vec<Slot>> =
        subj_sg.iter().chain(subj_pl.iter()).cloned().collect();

    // ---- number-independent predicates (pair with any subject) ----
    // "to" tags as a Preposition; the infinitive verb is the bare VerbPl form.
    let mut pred_ni: Vec<Vec<Slot>> = vec![
        // infinitive (control) complements
        vec![r(VerbPast), r(Preposition), r(VerbPl)],                                  // wanted to eat
        vec![r(VerbPast), r(Preposition), r(VerbPl), r(Determiner), r(NounSg)],        // wanted to eat the apple
        vec![r(VerbPast), r(Preposition), r(VerbPl), r(Determiner), r(Adjective), r(NounSg)], // tried to read a big book
        vec![r(VerbPast), r(Preposition), r(VerbPl), r(NounPl)],                       // wanted to eat apples
        vec![r(VerbPast), r(Preposition), r(VerbPl), r(Preposition), r(Determiner), r(NounSg)], // wanted to walk in the park
        // object complements
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Adjective)],                     // painted the house red
        vec![r(VerbPast), r(PronounObj), r(Adjective)],                               // called him crazy
        vec![r(VerbPast), r(PronounObj), r(Determiner), r(NounSg)],                   // called him a hero
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Determiner), r(NounSg)],         // considered the boy a hero
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg), r(Determiner), r(NounSg)], // gave the old man a book
        // coordinated verb phrases (same subject)
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Conjunction), r(VerbPast), r(Determiner), r(NounSg)], // ate the apple and drank the milk
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Conjunction), r(VerbPast)],      // ate the apple and left
        vec![r(VerbPast), r(Conjunction), r(VerbPast), r(Determiner), r(NounSg)],      // stood and ate the apple
        vec![r(VerbPast), r(Adverb), r(Conjunction), r(VerbPast), r(Adverb)],          // ate quickly and left quietly
        // passive with a by-agent
        vec![r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(NounSg)],        // is loved by the boy
        vec![r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // is built in the old house
        vec![r(VerbBe), r(VerbPast), r(Adverb)],                                      // is loved dearly
        // be + coordinated predicate adjectives
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],                  // is happy and healthy
        vec![r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(Adjective)],        // is very happy and healthy
        // modal + passive / coordination / object complement
        vec![r(Auxiliary), r(VerbBe), r(VerbPast)],                                   // can be broken
        vec![r(Auxiliary), r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(NounSg)], // can be loved by the boy
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg), r(Conjunction), r(VerbPl), r(Determiner), r(NounSg)], // can eat the apple and drink the milk
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg), r(Adjective)],         // can paint the house red
        vec![r(Auxiliary), r(VerbPl), r(Preposition), r(VerbPl), r(Determiner), r(NounSg)], // can want to eat the apple (rare but well-formed: "may try to eat...")
    ];
    // a couple of past-tense control variants with a following object complement
    pred_ni.extend(vec![
        vec![r(VerbPast), r(Preposition), r(VerbPl), r(PronounObj)],                  // wanted to see him
        vec![r(VerbPast), r(PronounObj), r(Preposition), r(VerbPl)],                  // wanted him to leave (ECM)
    ]);

    // ---- present finite predicates, parameterised by verb form ----
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone()), r(Preposition), r(VerbPl)],                                  // wants to eat
            vec![r(v.clone()), r(Preposition), r(VerbPl), r(Determiner), r(NounSg)],        // wants to eat the apple
            vec![r(v.clone()), r(Preposition), r(VerbPl), r(NounPl)],                       // wants to eat apples
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Adjective)],                     // paints the house red
            vec![r(v.clone()), r(PronounObj), r(Adjective)],                               // calls him crazy
            vec![r(v.clone()), r(PronounObj), r(Determiner), r(NounSg)],                   // calls him a hero
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Determiner), r(NounSg)],         // gives the boy a book
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Conjunction), r(v.clone()), r(Determiner), r(NounSg)], // eats the apple and drinks the milk
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Conjunction), r(v.clone())],     // eats the apple and leaves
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

    // Adjunct dimensions:
    //   - an optional fronted adverb ("quickly the boy wanted to eat"),
    //   - a trailing suffix: none, a bare PP, a modifier-bearing PP, or a
    //     trailing subordinate clause (the new clause-combining shape).
    let pp_bare: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];               // in the house
    let pp_adj: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Adjective), r(NounSg)];    // in the big house
    let sub_sg: Vec<Slot> = vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast)];     // because the boy left
    let sub_pron: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbPast)];             // because they left
    let sub_obj: Vec<Slot> =
        vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg)]; // because the boy ate the apple
    let trailing_suffixes: Vec<Vec<Slot>> = vec![
        vec![],
        pp_bare,
        pp_adj,
        sub_sg,
        sub_pron,
        sub_obj,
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
        lexicon.add_pattern_with_purpose(&format!("cf4_{:05}", i), cand, s.clone());
    }
}
