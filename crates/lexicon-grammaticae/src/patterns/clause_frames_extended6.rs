// patterns/clause_frames_extended6.rs - Sixteenth-wave systematic clause frames.
//
// The earlier systematic waves covered post-verbal gaps (11th-13th), non-finite
// and coordinated complements (14th) and relative-clause-modified NPs (15th).
// Every one of them built its clauses from SIMPLE PAST or bare present
// predicates over FLAT subject NPs. This wave adds the two productive
// dimensions they all left untouched:
//
//   * richer SUBJECTS   - PP-postmodified ("the boy in the house ...") and
//                         coordinated ("the boy and the girl ..."), and
//   * richer PREDICATES - progressive ("is eating"), ditransitive ("gave the
//                         man the apple"), copular PP/adjective/nominal, and
//                         modal.
//
// It also widens the adjunct dimensions: the leading slot now admits a fronted
// PP as well as an adverb, and the trailing set grows from 8 shapes to 15.
//
// AGREEMENT. Two tag facts (confirmed with examples/probe_list.rs, quoting the
// resolver's actual output) drive how the predicates are grouped:
//
//   * the PERFECT is deliberately NOT generated here. Its frame would be
//     [VerbSg|VerbPl, VerbPast], which is too generic: it matches "has eaten"
//     but equally "eats made", and adding it measurably ACCEPTED junk that the
//     engine rejected before ("the boy eats made the apple"). The zero-ratchet
//     cannot see over-acceptance, so that was caught by probing near-misses by
//     hand. Perfect aspect is already covered by gap_closers2 and elsewhere.
//   * the PROGRESSIVE, by contrast, is safe and number-independent: both "is
//     eating" and "are eating" resolve to [VerbBe, VerbIng], since VerbBe does
//     not encode number at the tag level.
//     The matcher's agreement walk still checks the surface word, so a single
//     number-independent frame is correct here and does not over-accept.
//
// A coordinated subject ("the boy and the girl") is plural, so it lives in the
// plural group and pairs with VerbPl.
//
// Every atomic piece below was validated as a whole sentence before being used
// as a building block - authoring a systematic wave against unverified shapes
// is the fastest way to break the generated_corpus ratchet at zero.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- subject NPs, singular ------------------------------------------
    let subj_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],                                              // the boy
        vec![r(Determiner), r(Adjective), r(NounSg)],                                // the old boy
        // NB no bare PronounSg3 subject here. "he" resolves PronounSubj in these
        // frames, so a PronounSg3 slot can never match and the pattern would be
        // unsatisfiable — exactly what the generated_corpus ratchet catches.
        vec![r(Adjective), r(NounSg)],                                               // old boy
        vec![r(Determiner), r(Ordinal), r(NounSg)],                                  // the first boy
        vec![r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)],    // the boy in the house
        vec![r(Determiner), r(Adjective), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the old boy in the house
    ];

    // ---- subject NPs, plural (incl. coordination) ------------------------
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],                                                        // they
        vec![r(Determiner), r(NounPl)],                                              // the boys
        vec![r(Determiner), r(Adjective), r(NounPl)],                                // the old boys
        vec![r(Number), r(NounPl)],                                                  // three boys
        vec![r(Adjective), r(NounPl)],                                               // old boys
        vec![r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg)],    // the boys in the house
        vec![r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg)],    // the boy and the girl
    ];
    let subj_all: Vec<Vec<Slot>> = subj_sg.iter().chain(subj_pl.iter()).cloned().collect();

    // ---- number-INDEPENDENT predicates ------------------------------------
    // Past, progressive (VerbBe carries no number tag), copular and modal.
    let pred_ni: Vec<Vec<Slot>> = vec![
        vec![r(VerbPast)],                                                           // left
        vec![r(VerbPast), r(Determiner), r(NounSg)],                                 // ate the apple
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg)],                   // ate the red apple
        vec![r(VerbPast), r(NounPl)],                                                // ate apples
        vec![r(VerbPast), r(PronounObj)],                                            // saw him
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Determiner), r(NounSg)],       // gave the man the apple
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // ate the apple in the house
        vec![r(VerbPast), r(Preposition), r(Determiner), r(NounSg)],                 // walked in the house
        vec![r(VerbBe), r(VerbIng)],                                                 // is eating
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)],                       // is eating the apple
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(Adjective), r(NounSg)],         // is eating the red apple
        vec![r(VerbBe), r(Preposition), r(Determiner), r(NounSg)],                   // is in the house
        vec![r(VerbBe), r(Adjective)],                                               // is old
        vec![r(VerbBe), r(Adjective), r(Preposition), r(Determiner), r(NounSg)],     // is old in the house
        vec![r(VerbBe), r(Determiner), r(NounSg)],                                   // is a man
        vec![r(Auxiliary), r(VerbBase)],                                             // can leave
        vec![r(Auxiliary), r(VerbBase), r(Determiner), r(NounSg)],                   // can eat the apple
        vec![r(VerbBe), r(VerbIng), r(Preposition), r(Determiner), r(NounSg)],       // is eating in the house
        vec![r(Auxiliary), r(VerbBase), r(Preposition), r(Determiner), r(NounSg)],   // can walk in the house
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],                 // is old and big
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // ate the red apple in the house
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],                                  // is seeing him
        vec![r(VerbBe), r(Adjective), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // is old in the big house
        vec![r(Auxiliary), r(VerbBase), r(PronounObj)],                              // can see him
        vec![r(Auxiliary), r(VerbBase), r(Determiner), r(Adjective), r(NounSg)],     // can eat the red apple
        vec![r(VerbPast), r(NounPl), r(Preposition), r(Determiner), r(NounSg)],      // ate apples in the house
        vec![r(VerbBe), r(Determiner), r(Adjective), r(NounSg)],                     // is a big man
    ];

    // ---- number-DEPENDENT predicates, parameterised by the finite verb ----
    // Simple present ...
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                                      // eats
            vec![r(v.clone()), r(Determiner), r(NounSg)],                            // eats the apple
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg)],              // eats the red apple
            vec![r(v.clone()), r(PronounObj)],                                       // sees him
            vec![r(v.clone()), r(NounPl)],                                           // eats apples
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Determiner), r(NounSg)],  // gives the man the apple
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounSg)],            // walks in the house
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // eats the apple in the house
        ]
    };
    // ---- build the base clauses ------------------------------------------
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

    // ---- adjunct dimensions ----------------------------------------------
    let pp: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];               // in the house
    let pp_adj: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Adjective), r(NounSg)]; // in the big house
    let pp_pl: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounPl)];            // among the houses
    let pp_bare: Vec<Slot> = vec![r(Preposition), r(NounPl)];                         // in houses
    let sub_sg: Vec<Slot> = vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast)]; // because the boy left
    let sub_pron: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbPast)];      // because they left
    let sub_obj: Vec<Slot> =
        vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg)]; // because the boy ate the apple
    let sub_pron_obj: Vec<Slot> =
        vec![r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)];  // because they ate the apple

    let cat = |a: &[Slot], b: &[Slot]| -> Vec<Slot> {
        let mut v = a.to_vec();
        v.extend(b.iter().cloned());
        v
    };

    // 15 trailing shapes.
    let trailing: Vec<Vec<Slot>> = vec![
        vec![],
        pp.clone(),
        pp_adj.clone(),
        pp_pl,
        pp_bare,
        sub_sg,
        sub_pron.clone(),
        sub_obj,
        sub_pron_obj,
        cat(&pp, &pp_adj),                       // in the house in the big house
        vec![r(Adverb)],                         // quickly
        cat(&[r(Adverb)], &pp),                  // quickly in the house
        cat(&pp, &[r(Adverb)]),                  // in the house quickly
        cat(&pp, &sub_pron),                     // in the house because they left
        cat(&pp_adj, &pp),                       // in the big house in the house
    ];

    // 3 leading shapes: nothing, a fronted adverb, or a fronted PP.
    let leading: Vec<Vec<Slot>> = vec![vec![], vec![r(Adverb)], pp.clone()];

    let s = PatternPurpose::Sentence;
    let mut i = 0usize;
    for lead in &leading {
        for suffix in &trailing {
            for clause in &base {
                let mut slots: Vec<Slot> = lead.clone();
                slots.extend(clause.iter().cloned());
                slots.extend(suffix.iter().cloned());
                lexicon.add_pattern_with_purpose(&format!("cf6_{:05}", i), slots, s.clone());
                i += 1;
            }
        }
    }
}
