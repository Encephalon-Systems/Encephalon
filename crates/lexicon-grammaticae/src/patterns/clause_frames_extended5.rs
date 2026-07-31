// patterns/clause_frames_extended5.rs - Fifteenth-wave systematic clause frames.
//
// The previous systematic waves (11th-14th) used only *flat* subject and object
// noun phrases. This wave adds the productive dimension they never touched:
// noun phrases modified by a (subject-gap) relative clause, both in subject and
// object position:
//
//   - relative-clause subjects   ("the boy who left ate the apple"),
//   - relative-clause objects     ("the boy saw the man who left"),
//   - and the two combined        ("the boy who left saw the man who ran").
//
// Only subject-gap relatives are generated ("who/that" immediately followed by
// the clause verb), because those resolve cleanly to PronounSubj + verb; the
// relative-clause verb is VerbPast (number-independent) so it never conflicts
// with the head noun's number. The MAIN predicate still agrees with the head:
// present finite predicates are paired with VerbSg for singular heads and VerbPl
// for plural / pronoun heads, and agreement remains centrally enforced by the
// matcher.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- relative-clause-modified subject NPs (subject-gap, VerbPast rel verb) ----
    let subj_rel_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast)],                                   // the boy who left
        vec![r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)],         // the boy who saw the man
        vec![r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(PronounObj)],                    // the boy who saw him
        vec![r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Preposition), r(Determiner), r(NounSg)], // the boy who walked in the park
        vec![r(Determiner), r(Adjective), r(NounSg), r(PronounSubj), r(VerbPast)],                     // the old boy who left
        vec![r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(NounSg)], // the boy who saw the old man
    ];
    let subj_rel_pl: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast)],                                   // the boys who left
        vec![r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)],         // the boys who saw the man
        vec![r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast), r(PronounObj)],                    // the boys who saw him
        vec![r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast), r(Preposition), r(Determiner), r(NounSg)], // the boys who walked in the park
        vec![r(Determiner), r(Adjective), r(NounPl), r(PronounSubj), r(VerbPast)],                     // the old boys who left
        vec![r(Number), r(NounPl), r(PronounSubj), r(VerbPast)],                                       // three boys who left
    ];
    let subj_rel_all: Vec<Vec<Slot>> =
        subj_rel_sg.iter().chain(subj_rel_pl.iter()).cloned().collect();

    // ---- plain subject NPs (for the relative-clause-OBJECT predicates) ----
    let simple_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],
        vec![r(Determiner), r(Adjective), r(NounSg)],
        vec![r(PronounSg3)],
        vec![r(Adjective), r(NounSg)],
        vec![r(Determiner), r(Ordinal), r(NounSg)],
    ];
    let simple_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],
        vec![r(Determiner), r(NounPl)],
        vec![r(Determiner), r(Adjective), r(NounPl)],
        vec![r(Number), r(NounPl)],
        vec![r(Adjective), r(NounPl)],
    ];
    let simple_all: Vec<Vec<Slot>> =
        simple_sg.iter().chain(simple_pl.iter()).cloned().collect();

    // ---- main predicates that pair with ANY subject (number-independent) ----
    let pred_ni: Vec<Vec<Slot>> = vec![
        vec![r(VerbPast)],                                                          // left
        vec![r(VerbPast), r(Determiner), r(NounSg)],                               // saw the man
        vec![r(VerbPast), r(NounPl)],                                              // saw men
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg)],                 // saw the old man
        vec![r(VerbPast), r(PronounObj)],                                         // saw him
        vec![r(VerbPast), r(Preposition), r(Determiner), r(NounSg)],               // walked in the park
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Adverb)],                    // saw the man quickly
        vec![r(VerbBe), r(Adjective)],                                            // is happy
        vec![r(VerbBe), r(Preposition), r(Determiner), r(NounSg)],                 // is in the house
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)],                     // is reading the book
        vec![r(VerbBe), r(VerbIng)],                                              // is sleeping
        vec![r(Auxiliary), r(VerbPl)],                                            // can leave
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg)],                   // can see the man
        vec![r(Auxiliary), r(VerbBe), r(Adjective)],                              // can be happy
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // saw the man in the house
        vec![r(VerbBe), r(Determiner), r(NounSg)],                                // is a man
    ];

    // present finite main predicates, parameterised by verb form.
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                                    // leaves
            vec![r(v.clone()), r(Determiner), r(NounSg)],                          // sees the man
            vec![r(v.clone()), r(NounPl)],                                         // sees men
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg)],            // sees the old man
            vec![r(v.clone()), r(PronounObj)],                                     // sees him
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounSg)],          // walks in the park
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Adverb)],               // sees the man quickly
        ]
    };

    // ---- predicates whose OBJECT carries a subject-gap relative clause ----
    let pred_relobj_ni: Vec<Vec<Slot>> = vec![
        vec![r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast)],                       // saw the man who left
        vec![r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)], // saw the man who ate the apple
        vec![r(VerbPast), r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast)],                       // saw the men who left
        vec![r(Auxiliary), r(VerbPl), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast)],           // can see the man who left
    ];
    let pred_relobj_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone()), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast)],                  // sees the man who left
            vec![r(v.clone()), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)], // sees the man who ate the apple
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

    // Group A: relative-clause subjects × main predicates.
    push_cross(&mut base, &subj_rel_all, &pred_ni);
    push_cross(&mut base, &subj_rel_sg, &pred_present(VerbSg));
    push_cross(&mut base, &subj_rel_pl, &pred_present(VerbPl));

    // Group B: plain subjects × relative-clause-object predicates.
    push_cross(&mut base, &simple_all, &pred_relobj_ni);
    push_cross(&mut base, &simple_sg, &pred_relobj_present(VerbSg));
    push_cross(&mut base, &simple_pl, &pred_relobj_present(VerbPl));

    // Adjunct dimensions: optional fronted adverb × a trailing suffix.
    let pp_bare: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];               // in the house
    let pp_adj: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Adjective), r(NounSg)];   // in the big house
    let pp_pl: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounPl)];                  // among the houses
    let sub_sg: Vec<Slot> = vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast)];    // because the boy left
    let sub_pron: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbPast)];            // because they left
    let sub_obj: Vec<Slot> =
        vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg)]; // because the boy ate the apple
    let mut two_pp: Vec<Slot> = pp_bare.clone();
    two_pp.extend(pp_adj.iter().cloned());                                                  // in the house in the big house
    let trailing_suffixes: Vec<Vec<Slot>> = vec![
        vec![],
        pp_bare.clone(),
        pp_adj.clone(),
        pp_pl,
        sub_sg,
        sub_pron,
        sub_obj,
        two_pp,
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
        lexicon.add_pattern_with_purpose(&format!("cf5_{:05}", i), cand, s.clone());
    }
}
