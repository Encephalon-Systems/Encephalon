// patterns/prose_coord.rs - Clauses with a coordinated noun-phrase object.
//
// Expository prose constantly conjoins two objects: "He studied law and
// medicine", "Garnet continued his ministry and activism", "The movement
// promoted abolition and temperance". The base transitive frames stop at a
// single object, so the "and <second object>" left nothing to match. This wave
// adds {subject} + past verb + NP + "and" + NP, with an optional trailing
// prepositional phrase, each NP's determiner and adjective optional.
//
// Past tense only: it never disagrees with the subject, so the agreement walk
// imposes no extra gating (cf. prose_frames, which must gate the present tense).

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;

    let subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
        ("nounpl", &[NounPl]),
    ];
    let nouns: &[(&str, WordType)] = &[("sg", NounSg), ("pl", NounPl)];

    // One coordinated-object noun phrase: (det) (adj) noun.
    let np = |slots: &mut Vec<Slot>, head: WordType| {
        slots.push(o(Determiner));
        slots.push(o(Adjective));
        slots.push(r(head));
    };

    for (sl, ss) in subjects {
        for (o1l, o1) in nouns {
            for (o2l, o2) in nouns {
                // subject + VerbPast + NP1 + and + NP2
                let mut base: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
                base.push(r(VerbPast));
                np(&mut base, o1.clone());
                base.push(r(Conjunction));
                np(&mut base, o2.clone());
                lexicon.add_pattern_with_purpose(
                    &format!("pco_{sl}_{o1l}_and_{o2l}"), base.clone(), sent.clone());

                // ... + trailing prepositional phrase ("through the civil war era")
                let mut with_pp = base.clone();
                with_pp.push(r(Preposition));
                with_pp.push(o(Determiner));
                with_pp.push(o(Adjective));
                with_pp.push(r(NounSg));
                lexicon.add_pattern_with_purpose(
                    &format!("pco_{sl}_{o1l}_and_{o2l}_pp"), with_pp, sent.clone());
            }
        }
    }
}
