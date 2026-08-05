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

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- subject NPs, singular ------------------------------------------
    // ---- the subject: ONE composed slot ----------------------------------
    //
    // Two hand-split tables — singular shapes and plural shapes — used to be
    // crossed against every predicate, the split existing only so each subject
    // met the verb form it licenses. The matcher's agreement walk now reaches
    // inside a composed noun phrase (`Lexicon::flattenings`), so that is its
    // job, and the shapes live once in `patterns/noun_phrase.rs`.
    let np = || Slot::sub(Category::NounPhrase);


    // ---- number-INDEPENDENT predicates ------------------------------------
    // Past, progressive (VerbBe carries no number tag), copular and modal.
    let pred_ni: Vec<Vec<Slot>> = vec![
        vec![r(VerbPast)],                                                           // left
        vec![r(VerbPast), np()],                                 // ate the apple
        vec![r(VerbPast), np()],                   // ate the red apple
        vec![r(VerbPast), np()],                                                // ate apples
        vec![r(VerbPast), r(PronounObj)],                                            // saw him
        vec![r(VerbPast), np(), np()],       // gave the man the apple
        vec![r(VerbPast), np(), r(Preposition), np()], // ate the apple in the house
        vec![r(VerbPast), r(Preposition), np()],                 // walked in the house
        vec![r(VerbBe), r(VerbIng)],                                                 // is eating
        vec![r(VerbBe), r(VerbIng), np()],                       // is eating the apple
        vec![r(VerbBe), r(VerbIng), np()],         // is eating the red apple
        vec![r(VerbBe), r(Preposition), np()],                   // is in the house
        vec![r(VerbBe), r(Adjective)],                                               // is old
        vec![r(VerbBe), r(Adjective), r(Preposition), np()],     // is old in the house
        vec![r(VerbBe), np()],                                   // is a man
        vec![r(Auxiliary), r(VerbBase)],                                             // can leave
        vec![r(Auxiliary), r(VerbBase), np()],                   // can eat the apple
        vec![r(VerbBe), r(VerbIng), r(Preposition), np()],       // is eating in the house
        vec![r(Auxiliary), r(VerbBase), r(Preposition), np()],   // can walk in the house
        vec![r(VerbBe), r(Adjective), r(Conjunction), r(Adjective)],                 // is old and big
        vec![r(VerbPast), np(), r(Preposition), np()], // ate the red apple in the house
        vec![r(VerbBe), r(VerbIng), r(PronounObj)],                                  // is seeing him
        vec![r(VerbBe), r(Adjective), r(Preposition), np()], // is old in the big house
        vec![r(Auxiliary), r(VerbBase), r(PronounObj)],                              // can see him
        vec![r(Auxiliary), r(VerbBase), np()],     // can eat the red apple
        vec![r(VerbPast), np(), r(Preposition), np()],      // ate apples in the house
        vec![r(VerbBe), np()],                     // is a big man
    ];

    // ---- number-DEPENDENT predicates, parameterised by the finite verb ----
    // Simple present ...
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                                      // eats
            vec![r(v.clone()), np()],                            // eats the apple
            vec![r(v.clone()), np()],              // eats the red apple
            vec![r(v.clone()), r(PronounObj)],                                       // sees him
            vec![r(v.clone()), np()],                                           // eats apples
            vec![r(v.clone()), np(), np()],  // gives the man the apple
            vec![r(v.clone()), r(Preposition), np()],            // walks in the house
            vec![r(v.clone()), np(), r(Preposition), np()], // eats the apple in the house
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
    push_cross(&mut base, &[vec![np()]], &pred_ni);
    push_cross(&mut base, &[vec![np()]], &pred_present(VerbSg));
    push_cross(&mut base, &[vec![np()]], &pred_present(VerbPl));

    // ---- adjunct dimensions ----------------------------------------------
    let pp: Vec<Slot> = vec![r(Preposition), np()];               // in the house
    let pp_adj: Vec<Slot> = vec![r(Preposition), np()]; // in the big house
    let pp_pl: Vec<Slot> = vec![r(Preposition), np()];            // among the houses
    let pp_bare: Vec<Slot> = vec![r(Preposition), np()];                         // in houses
    let sub_sg: Vec<Slot> = vec![r(Conjunction), np(), r(VerbPast)]; // because the boy left
    let sub_pron: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbPast)];      // because they left
    let sub_obj: Vec<Slot> =
        vec![r(Conjunction), np(), r(VerbPast), np()]; // because the boy ate the apple
    let sub_pron_obj: Vec<Slot> =
        vec![r(Conjunction), r(PronounSubj), r(VerbPast), np()];  // because they ate the apple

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
