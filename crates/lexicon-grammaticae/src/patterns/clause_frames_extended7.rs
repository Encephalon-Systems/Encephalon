// patterns/clause_frames_extended7.rs - Seventeenth-wave systematic clause frames.
//
// Waves 11-16 built every clause from FLAT or PP-postmodified noun phrases, and
// their predicates were active. Three productive dimensions were never crossed
// with the rest of the grammar, and all three turned up in ordinary use rather
// than in theory — a user teaching Lexi about their family hit every one:
//
//   * POSSESSIVE noun phrases   - "my mother's dog", "the boy's old dog".
//     The possessive clitic resolves Determiner, so these read as two
//     determiners in a row, which is why they were easy to miss.
//   * PROPER-NOUN noun phrases  - "Jovetta", "Jovetta and Brenda", and the
//     appositive "my mother Jovetta" — as subjects, as objects, and as
//     copular predicates. Proper-noun slots are the ones this grammar has
//     repeatedly forgotten (see possessive_proper_predicates.rs,
//     copular_proper_predicates.rs, passive_naming.rs, each of which closed one
//     more corner of the same hole by hand).
//   * PARTITIVE subjects        - "one of my mothers", "some of the boys".
//   * The PASSIVE, which waves 11-16 only ever produced as a trailing
//     participial, not as a main predicate: "was seen", "was named Jovetta",
//     "was given the apple", "was seen in the house".
//
// AGREEMENT. Subjects are split into singular and plural groups and paired with
// VerbSg / VerbPl for the simple present; number-independent predicates (past,
// passive, progressive, copular, modal) take both. Two shapes deserve a note:
//
//   * "one of my mothers" and "some of the boys" have the SAME slot sequence
//     (Determiner Preposition Determiner NounPl) but opposite agreement. Both
//     readings are generated, in both groups; the matcher's agreement walk
//     looks at the surface words and admits whichever is right, so the pair
//     costs nothing and closing over one of them would lose the other.
//   * a coordination is plural however singular its parts ("Jovetta and Brenda
//     ARE"), so it lives in the plural group.
//
// The PERFECT is still not generated, for the reason wave 16 recorded: its
// frame [VerbSg|VerbPl, VerbPast] also matches "eats made", and the zero-ratchet
// cannot see over-acceptance.
//
// Every atom below was verified as a WHOLE SENTENCE first
// (examples/probe_wave17_atoms.rs and probe_wave17_adjuncts.rs), because a wave
// multiplies its atoms: one unsatisfiable shape becomes hundreds of dead
// patterns and fails the ratchet on every one. That check earned its keep — the
// trailing adjunct "because Jovetta left" turned out NOT to validate after a
// plural main clause, and was dropped rather than shipped dead.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // ---- subject NPs, singular -------------------------------------------
    let subj_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(Determiner), r(NounSg)],                  // my mother's dog
        vec![r(Determiner), r(Determiner), r(Adjective), r(NounSg)],    // the boy's old dog
        vec![r(ProperNoun)],                                            // Jovetta
        vec![r(Determiner), r(NounSg), r(ProperNoun)],                  // my mother Jovetta
        vec![r(Determiner), r(Preposition), r(Determiner), r(NounPl)],  // one of my mothers
        vec![r(Determiner), r(NounSg)],                                 // the boy
        vec![r(Determiner), r(Adjective), r(NounSg)],                   // the old boy
        vec![r(Adjective), r(NounSg)],                                  // old boy
        vec![r(Determiner), r(Ordinal), r(NounSg)],                     // the first boy
        vec![r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // the boy in the house
    ];

    // ---- subject NPs, plural ---------------------------------------------
    let subj_pl: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(Determiner), r(NounPl)],                  // my mother's dogs
        vec![r(ProperNoun), r(Conjunction), r(ProperNoun)],             // Jovetta and Brenda
        vec![r(Determiner), r(Preposition), r(Determiner), r(NounPl)],  // some of the boys
        vec![r(PronounSubj)],                                           // they
        vec![r(Determiner), r(NounPl)],                                 // the boys / my mothers
        vec![r(Determiner), r(Adjective), r(NounPl)],                   // the old boys
        vec![r(Number), r(NounPl)],                                     // three boys
        vec![r(Adjective), r(NounPl)],                                  // old boys
        vec![r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg)], // the boys in the house
        vec![r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg)], // the boy and the girl
    ];
    let subj_all: Vec<Vec<Slot>> = subj_sg.iter().chain(subj_pl.iter()).cloned().collect();

    // ---- number-INDEPENDENT predicates ------------------------------------
    let pred_ni: Vec<Vec<Slot>> = vec![
        // Passive as a MAIN predicate — the dimension waves 11-16 never had.
        vec![r(VerbBe), r(VerbPast)],                                            // was seen
        vec![r(VerbBe), r(VerbPast), r(ProperNoun)],                             // was named Jovetta
        vec![r(VerbBe), r(VerbPast), r(Determiner), r(NounSg)],                  // was given the apple
        vec![r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(NounSg)],  // was seen in the house
        vec![r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(Adjective), r(NounSg)], // was seen in the big house
        // Proper-noun predicates and objects.
        vec![r(VerbBe), r(ProperNoun)],                                          // is Jovetta
        vec![r(VerbPast), r(ProperNoun)],                                        // saw Jovetta
        vec![r(VerbBe), r(VerbIng), r(ProperNoun)],                              // is seeing Jovetta
        vec![r(Auxiliary), r(VerbBase), r(ProperNoun)],                          // can see Jovetta
        // Possessive objects.
        vec![r(VerbPast), r(Determiner), r(Determiner), r(NounSg)],              // ate my mother's apple
        vec![r(VerbPast), r(Determiner), r(Determiner), r(Adjective), r(NounSg)],// saw the boy's old dog
        vec![r(VerbBe), r(Determiner), r(Determiner), r(NounSg)],                // is my mother's dog
        vec![r(Auxiliary), r(VerbBase), r(Determiner), r(Determiner), r(NounSg)],// can eat my mother's apple
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(Determiner), r(NounSg)],    // is eating my mother's apple
        // Carried over from wave 16 so the new SUBJECTS get the full predicate
        // range rather than only the new predicates.
        vec![r(VerbPast)],                                                       // left
        vec![r(VerbPast), r(Determiner), r(NounSg)],                             // ate the apple
        vec![r(VerbPast), r(Determiner), r(Adjective), r(NounSg)],               // ate the red apple
        vec![r(VerbPast), r(NounPl)],                                            // ate apples
        vec![r(VerbPast), r(PronounObj)],                                        // saw him
        vec![r(VerbPast), r(Preposition), r(Determiner), r(NounSg)],             // walked in the house
        vec![r(VerbPast), r(Determiner), r(NounSg), r(Determiner), r(NounSg)],   // gave the man the apple
        vec![r(VerbBe), r(VerbIng)],                                             // is eating
        vec![r(VerbBe), r(VerbIng), r(Determiner), r(NounSg)],                   // is eating the apple
        vec![r(VerbBe), r(Adjective)],                                           // is old
        vec![r(VerbBe), r(Determiner), r(NounSg)],                               // is a man
        vec![r(VerbBe), r(Determiner), r(Adjective), r(NounSg)],                 // is the old boy
        vec![r(VerbBe), r(Preposition), r(Determiner), r(NounSg)],               // is in the house
        vec![r(Auxiliary), r(VerbBase)],                                         // can leave
        vec![r(Auxiliary), r(VerbBase), r(Determiner), r(NounSg)],               // can eat the apple
    ];

    // ---- number-DEPENDENT predicates --------------------------------------
    let pred_present = |v: WordType| -> Vec<Vec<Slot>> {
        vec![
            vec![r(v.clone())],                                                  // eats
            vec![r(v.clone()), r(ProperNoun)],                                   // sees Jovetta
            vec![r(v.clone()), r(Determiner), r(Determiner), r(NounSg)],         // eats my mother's apple
            vec![r(v.clone()), r(Determiner), r(NounSg)],                        // eats the apple
            vec![r(v.clone()), r(Determiner), r(Adjective), r(NounSg)],          // eats the red apple
            vec![r(v.clone()), r(PronounObj)],                                   // sees him
            vec![r(v.clone()), r(NounPl)],                                       // eats apples
            vec![r(v.clone()), r(Preposition), r(Determiner), r(NounSg)],        // walks in the house
            vec![r(v.clone()), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)], // eats the apple in the house
        ]
    };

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

    // ---- adjuncts ----------------------------------------------------------
    let pp: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];
    let pp_adj: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Adjective), r(NounSg)];
    let pp_pl: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounPl)];
    let pp_bare: Vec<Slot> = vec![r(Preposition), r(NounPl)];                               // in houses
    let pp_adj_pl: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Adjective), r(NounPl)];// among the big houses
    let pp_poss: Vec<Slot> = vec![r(Preposition), r(Determiner), r(Determiner), r(NounSg)]; // in my mother's house
    let pp_propn: Vec<Slot> = vec![r(Preposition), r(ProperNoun)];                          // with Jovetta
    let sub_sg: Vec<Slot> = vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast)];
    let sub_pl: Vec<Slot> = vec![r(Conjunction), r(Determiner), r(NounPl), r(VerbPast)];
    let sub_pron: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbPast)];
    let sub_obj: Vec<Slot> =
        vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg)];
    let sub_pron_obj: Vec<Slot> =
        vec![r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)];
    let sub_cop: Vec<Slot> = vec![r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective)];
    let sub_psv: Vec<Slot> =
        vec![r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(VerbPast)];

    let cat = |a: &[Slot], b: &[Slot]| -> Vec<Slot> {
        let mut v = a.to_vec();
        v.extend(b.iter().cloned());
        v
    };

    // The full 25 x 4 cross-product of verified adjuncts — every shape the atoms
    // support, rather than a subset sized to a round number. ("because Jovetta
    // left" is the one deliberate absence: it does not validate after a plural
    // main clause; see the module note.)
    let trailing: Vec<Vec<Slot>> = vec![
        vec![],
        pp.clone(),
        pp_adj.clone(),
        pp_pl.clone(),
        pp_bare,
        pp_poss.clone(),
        pp_propn.clone(),
        pp_adj_pl,
        sub_sg,
        sub_pl,
        sub_pron.clone(),
        sub_obj,
        sub_pron_obj,
        sub_cop,
        sub_psv,
        vec![r(Adverb)],
        cat(&pp, &pp_adj),
        cat(&[r(Adverb)], &pp),
        cat(&pp, &[r(Adverb)]),
        cat(&pp, &sub_pron),
        cat(&pp_adj, &pp),
        cat(&[r(Adverb)], &sub_pron),
        cat(&pp, &pp_pl),
        cat(&pp_poss, &[r(Adverb)]),
        cat(&pp_propn, &pp),
    ];

    // 4 leading shapes: nothing, a fronted adverb, a fronted PP, and a fronted
    // possessive PP.
    let leading: Vec<Vec<Slot>> = vec![vec![], vec![r(Adverb)], pp.clone(), pp_poss.clone()];

    let s = PatternPurpose::Sentence;
    let mut i = 0usize;
    for lead in &leading {
        for suffix in &trailing {
            for clause in &base {
                let mut slots: Vec<Slot> = lead.clone();
                slots.extend(clause.iter().cloned());
                slots.extend(suffix.iter().cloned());
                lexicon.add_pattern_with_purpose(&format!("cf7_{:05}", i), slots, s.clone());
                i += 1;
            }
        }
    }
}
