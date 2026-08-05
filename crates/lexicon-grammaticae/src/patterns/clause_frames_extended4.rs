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


    // ---- number-independent predicates (pair with any subject) ----
    // "to" tags as a Preposition; the infinitive verb is the bare VerbPl form.
    let mut pred_ni: Vec<Vec<Slot>> = vec![
        // infinitive (control) complements
        vec![r(VerbPast), r(Preposition), r(VerbPl)],                                  // wanted to eat
        vec![r(VerbPast), r(Preposition), r(VerbPl), np()],        // wanted to eat the apple
        vec![r(VerbPast), r(Preposition), r(VerbPl), np()], // tried to read a big book
        vec![r(VerbPast), r(Preposition), r(VerbPl), np()],                       // wanted to eat apples
        vec![r(VerbPast), r(Preposition), r(VerbPl), r(Preposition), np()], // wanted to walk in the park
        // object complements
        vec![r(VerbPast), np(), r(Adjective)],                     // painted the house red
        vec![r(VerbPast), r(PronounObj), r(Adjective)],                               // called him crazy
        vec![r(VerbPast), r(PronounObj), np()],                   // called him a hero
        vec![r(VerbPast), np(), np()],         // considered the boy a hero
        vec![r(VerbPast), np(), np()], // gave the old man a book
        // coordinated verb phrases (same subject)
        vec![r(VerbPast), np(), r(Conjunction), r(VerbPast), np()], // ate the apple and drank the milk
        vec![r(VerbPast), np(), r(Conjunction), r(VerbPast)],      // ate the apple and left
        vec![r(VerbPast), r(Conjunction), r(VerbPast), np()],      // stood and ate the apple
        vec![r(VerbPast), r(Adverb), r(Conjunction), r(VerbPast), r(Adverb)],          // ate quickly and left quietly
        // passive with a by-agent
        vec![r(VerbBe), r(VerbPast), r(Preposition), np()],        // is loved by the boy
        vec![r(VerbBe), r(VerbPast), r(Preposition), np()], // is built in the old house
        vec![r(VerbBe), r(VerbPast), r(Adverb)],                                      // is loved dearly
        // be + coordinated predicate adjectives
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],                  // is happy and healthy
        vec![r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(Adjective)],        // is very happy and healthy
        // modal + passive / coordination / object complement
        vec![r(Auxiliary), r(VerbBe), r(VerbPast)],                                   // can be broken
        vec![r(Auxiliary), r(VerbBe), r(VerbPast), r(Preposition), np()], // can be loved by the boy
        vec![r(Auxiliary), r(VerbPl), np(), r(Conjunction), r(VerbPl), np()], // can eat the apple and drink the milk
        vec![r(Auxiliary), r(VerbPl), np(), r(Adjective)],         // can paint the house red
        vec![r(Auxiliary), r(VerbPl), r(Preposition), r(VerbPl), np()], // can want to eat the apple (rare but well-formed: "may try to eat...")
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
            vec![r(v.clone()), r(Preposition), r(VerbPl), np()],        // wants to eat the apple
            vec![r(v.clone()), r(Preposition), r(VerbPl), np()],                       // wants to eat apples
            vec![r(v.clone()), np(), r(Adjective)],                     // paints the house red
            vec![r(v.clone()), r(PronounObj), r(Adjective)],                               // calls him crazy
            vec![r(v.clone()), r(PronounObj), np()],                   // calls him a hero
            vec![r(v.clone()), np(), np()],         // gives the boy a book
            vec![r(v.clone()), np(), r(Conjunction), r(v.clone()), np()], // eats the apple and drinks the milk
            vec![r(v.clone()), np(), r(Conjunction), r(v.clone())],     // eats the apple and leaves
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

    // Adjunct dimensions:
    //   - an optional fronted adverb ("quickly the boy wanted to eat"),
    //   - a trailing suffix: none, a bare PP, a modifier-bearing PP, or a
    //     trailing subordinate clause (the new clause-combining shape).
    let pp_bare: Vec<Slot> = vec![r(Preposition), np()];               // in the house
    let pp_adj: Vec<Slot> = vec![r(Preposition), np()];    // in the big house
    let sub_sg: Vec<Slot> = vec![r(Conjunction), np(), r(VerbPast)];     // because the boy left
    let sub_pron: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbPast)];             // because they left
    let sub_obj: Vec<Slot> =
        vec![r(Conjunction), np(), r(VerbPast), np()]; // because the boy ate the apple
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
