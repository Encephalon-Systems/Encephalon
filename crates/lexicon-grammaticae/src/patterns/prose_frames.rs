// patterns/prose_frames.rs - Subject + transitive verb + object + PP adjunct.
//
// Biographical/expository prose is full of clauses like "He studied medicine at
// the university", "The doctor saved lives during the war", "Soldiers fought
// wars in Europe": a subject, a transitive verb, an object noun phrase, and a
// trailing prepositional adjunct. The base transitive frames stopped at the
// object ("He studied medicine." was fine) — once a PP followed, nothing
// matched. This wave fills the whole rectangle of {subject} x {tense} x
// {object number} x {PP-object number}, with the determiner and adjective inside
// each noun phrase optional (so "medicine", "the medicine", "the old medicine"
// all match). Generated in a loop to stay exhaustive without 60 hand copies.
//
// Subject-verb agreement is still enforced by the matcher's agreement walk, so
// the present-tense verb slots only accept a properly-agreeing subject
// ("she studies" yes, "she study" no); the past-tense slot agrees with anything.

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;

    // (label, subject slot types, allows a singular verb, allows a plural verb).
    // Past tense is always allowed (it does not inflect for number); the present
    // tense is gated by the subject's number so the loop never emits an
    // agreement-impossible frame ("the student study", "soldiers studies") that
    // the agreement walk would reject anyway. Pronouns span both numbers.
    let subjects: &[(&str, &[WordType], bool, bool)] = &[
        ("pro", &[PronounSubj], true, true),
        ("detn", &[Determiner, NounSg], true, false),
        ("detnp", &[Determiner, NounPl], false, true),
        ("name", &[ProperNoun], true, false),
        ("nounpl", &[NounPl], false, true),
    ];
    let nouns: &[(&str, WordType)] = &[("sg", NounSg), ("pl", NounPl)];

    for (sl, ss, allow_sg, allow_pl) in subjects {
        let mut verbs: Vec<(&str, WordType)> = vec![("past", VerbPast)];
        if *allow_sg { verbs.push(("sg", VerbSg)); }
        if *allow_pl { verbs.push(("pl", VerbPl)); }
        for (vl, vt) in &verbs {
            for (ol, ot) in nouns {
                for (ppl, pt) in nouns {
                    let mut slots: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
                    slots.push(r(vt.clone()));
                    // object noun phrase: (det) (adj) noun
                    slots.push(o(Determiner));
                    slots.push(o(Adjective));
                    slots.push(r(ot.clone()));
                    // prepositional adjunct: prep (det) (adj) noun
                    slots.push(r(Preposition));
                    slots.push(o(Determiner));
                    slots.push(o(Adjective));
                    slots.push(r(pt.clone()));
                    let name = format!("pf_{sl}_{vl}_obj{ol}_pp{ppl}");
                    lexicon.add_pattern_with_purpose(&name, slots, sent.clone());
                }
            }
        }
    }
}
