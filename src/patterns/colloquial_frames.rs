// patterns/colloquial_frames.rs - clause shapes from ordinary speech.
//
// Reported missing, all four from running prose rather than constructed
// examples:
//
//   "I thought I could take it all."   - a that-LESS complement clause, with a
//                                        floating quantifier after the object.
//   "Let me get you that dose."        - the let-imperative, whose complement is
//                                        a bare-infinitive clause of its own.
//   "And it will drive you insane."    - a clause opening with a coordinator,
//                                        and an object-complement adjective.
//   "Then it made me realize."         - causative "make" + bare infinitive.
//
// Two of these needed resolver work as well as patterns, and the tags below are
// what the resolver actually produces, not what the constructions "should" look
// like:
//
//   * "insane" had a thesaurus adjective entry but no lexicon home, so bulk
//     vocabulary classified it by suffix as a noun; and even once registered it
//     still resolved NounSg after an object pronoun, until rule 0-objcomp.
//   * "it" in object position resolves PronounSubj, not PronounObj, so the
//     object slot for it is written PronounSubj here. Authoring the "correct"
//     tag would have produced dead patterns.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::{o, r};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;
    let mut add = |name: &str, slots: Vec<Slot>| {
        lexicon.add_pattern_with_purpose(name, slots, s.clone());
    };

    // ---- that-less complement clauses -------------------------------------
    // "I thought I could take it all." The complement is a full clause with no
    // complementiser; the trailing "all" is a floating quantifier (Determiner).
    let subjects: [&[Slot]; 3] = [
        &[r(PronounSubj)],
        &[r(Determiner), r(NounSg)],
        &[r(ProperNoun)],
    ];
    let mut i = 0usize;
    for subj in subjects {
        for matrix in [VerbPast, VerbSg, VerbPl] {
            // ... I could take it (all)
            for tail in [vec![], vec![r(Determiner)]] {
                let mut v = subj.to_vec();
                v.extend([r(matrix.clone()), r(PronounSubj), r(Auxiliary), r(VerbBase)]);
                v.extend([r(PronounSubj)]);
                v.extend(tail.iter().cloned());
                add(&format!("colloq_thatless_{i:03}"), v);
                i += 1;
            }
            // ... I could take the apple
            let mut v = subj.to_vec();
            v.extend([
                r(matrix.clone()),
                r(PronounSubj),
                r(Auxiliary),
                r(VerbBase),
                r(Determiner),
                r(NounSg),
            ]);
            add(&format!("colloq_thatless_{i:03}"), v);
            i += 1;
            // ... I left / I ate the apple
            let mut v = subj.to_vec();
            v.extend([r(matrix.clone()), r(PronounSubj), r(VerbPast)]);
            add(&format!("colloq_thatless_{i:03}"), v);
            i += 1;
            let mut v = subj.to_vec();
            v.extend([
                r(matrix.clone()),
                r(PronounSubj),
                r(VerbPast),
                r(Determiner),
                r(NounSg),
            ]);
            add(&format!("colloq_thatless_{i:03}"), v);
            i += 1;
        }
    }

    // ---- let-imperative ----------------------------------------------------
    // "Let me get you that dose." — "let" takes an object plus a bare-infinitive
    // clause, which may itself be ditransitive.
    let mut i = 0usize;
    let let_tails: Vec<Vec<Slot>> = vec![
        vec![],                                                       // let me go
        vec![r(Determiner), r(NounSg)],                               // let me get the dose
        vec![r(PronounObj), r(Determiner), r(NounSg)],                // let me get you that dose
        vec![r(PronounObj)],                                          // let me see you
        vec![r(Determiner), r(Adjective), r(NounSg)],                 // let me get the last dose
        vec![r(Preposition), r(Determiner), r(NounSg)],               // let me go to the house
        vec![r(ProperNoun)],                                          // let me see Jovetta
        vec![r(PronounObj), r(Determiner), r(Adjective), r(NounSg)],  // let me get you that last dose
    ];
    for tail in &let_tails {
        let mut v = vec![r(VerbBase), r(PronounObj), r(VerbBase)];
        v.extend(tail.iter().cloned());
        add(&format!("colloq_let_{i:03}"), v);
        i += 1;
    }

    // ---- causative make / have / help + bare infinitive ---------------------
    // "Then it made me realize." The leading adverb is optional, so the bare
    // "It made me realize." is covered by the same family.
    let mut i = 0usize;
    for lead in [vec![], vec![r(Adverb)], vec![r(Conjunction)]] {
        for subj in [vec![r(PronounSubj)], vec![r(Determiner), r(NounSg)]] {
            for verb in [VerbPast, VerbSg, VerbPl] {
                for tail in [
                    vec![],
                    vec![r(Determiner), r(NounSg)],
                    vec![r(Preposition), r(Determiner), r(NounSg)],
                ] {
                    let mut v = lead.clone();
                    v.extend(subj.iter().cloned());
                    v.extend([r(verb.clone()), r(PronounObj), r(VerbBase)]);
                    v.extend(tail.iter().cloned());
                    add(&format!("colloq_caus_{i:03}"), v);
                    i += 1;
                }
            }
        }
    }

    // ---- object-complement adjective, and clauses opening with a coordinator -
    // "And it will drive you insane." A coordinator can open a sentence in
    // running prose; the leading slot is optional so the same family covers
    // "It will drive you insane."
    let mut i = 0usize;
    for lead in [vec![], vec![r(Conjunction)], vec![r(Adverb)]] {
        for subj in [
            vec![r(PronounSubj)],
            vec![r(Determiner), r(NounSg)],
            vec![r(ProperNoun)],
        ] {
            // will drive you insane / drives you insane / drove you insane
            let predicates: Vec<Vec<Slot>> = vec![
                vec![r(Auxiliary), r(VerbBase), r(PronounObj), r(Adjective)],
                vec![r(VerbPast), r(PronounObj), r(Adjective)],
                vec![r(VerbSg), r(PronounObj), r(Adjective)],
                vec![r(VerbPl), r(PronounObj), r(Adjective)],
                vec![r(Auxiliary), r(VerbBase), r(Determiner), r(NounSg), r(Adjective)],
                vec![r(VerbPast), r(Determiner), r(NounSg), r(Adjective)],
                // ...and with an adverb on the complement: "drive you completely insane"
                vec![r(Auxiliary), r(VerbBase), r(PronounObj), r(Adverb), r(Adjective)],
            ];
            for pred in predicates {
                let mut v = lead.clone();
                v.extend(subj.iter().cloned());
                v.extend(pred.iter().cloned());
                v.push(o(Adverb));
                add(&format!("colloq_objcomp_{i:03}"), v);
                i += 1;
            }
        }
    }
}
