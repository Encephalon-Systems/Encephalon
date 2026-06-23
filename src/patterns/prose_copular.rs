// patterns/prose_copular.rs - Copular subject + be + prepositional complement.
//
// Biographical prose constantly predicates a location, state, or relation with a
// copula and a full prepositional phrase: "He was in his early thirties", "They
// were in the resistance", "The camp was under heavy guard". The base copular
// frames handled a bare proper-noun complement ("he was in London") but not a PP
// whose object is a determined/modified noun phrase ("in his early thirties") —
// once a determiner or adjective sat inside the PP, nothing matched.
//
// This fills {subject} x {PP-object number}, with the determiner and adjective
// inside the prepositional object optional, mirroring prose_frames.rs. The
// copula (was/were) does not inflect for grammatical number in a way the
// agreement walk rejects here, so every subject pairs with VerbBe.

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;

    // (label, subject slot types) — same subject inventory as prose_frames.
    let subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
        ("name", &[ProperNoun]),
        ("nounpl", &[NounPl]),
    ];
    let nouns: &[(&str, WordType)] = &[("sg", NounSg), ("pl", NounPl)];

    for (sl, ss) in subjects {
        for (ppl, pt) in nouns {
            let mut slots: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
            slots.push(r(VerbBe));
            // prepositional complement: prep (det) (adj) noun
            slots.push(r(Preposition));
            slots.push(o(Determiner));
            slots.push(o(Adjective));
            slots.push(r(pt.clone()));
            let name = format!("pc_{sl}_pp{ppl}");
            lexicon.add_pattern_with_purpose(&name, slots, sent.clone());
        }
    }
}
