// patterns/prose_predicative.rs - Predicate-nominal copular clauses with an
// optional post-copula adverb and an optional trailing prepositional phrase.
//
// Biography is full of "X was a Y" identity statements that carry a stance adverb
// after the copula and/or a PP complement on the predicate noun: "Douglass was
// also a committed advocate for women's rights", "Lincoln was a champion of
// freedom", "She was already a prominent figure in the movement". The base
// copular frames cover a bare "{subject} was a {noun}", and prose_copular covers
// "{subject} was {PP}", but neither admitted the post-copula ADVERB ("was also
// a…") nor a PP hanging off the predicate noun for a non-pronoun subject — so
// "Douglass was also a leader" and "Lincoln was a champion of freedom" fell
// through.
//
// Frame: subject + VerbBe + (adverb) + determiner + (adjective) + noun + optional
// trailing PP. The copula does not trip the agreement walk, so every subject
// pairs with VerbBe and all instances are generator-satisfiable.

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;

    let subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("npl", &[NounPl]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
    ];
    let heads: &[(&str, WordType)] = &[("sg", NounSg), ("pl", NounPl)];

    for (sl, ss) in subjects {
        for (hl, ht) in heads {
            // Predicate-nominal core: subject + be + (adverb) + (det) + (adj) +
            // noun. The determiner is optional so a bare predicate nominal — a role
            // or mass noun ("Justice is love", "he is president", "they are
            // friends") — also matches, not only "is a leader".
            let mut core: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
            core.push(r(VerbBe));
            core.push(o(Adverb));
            core.push(o(Determiner));
            // A degree adverb may sit between the determiner and the adjective
            // ("the MOST influential abolitionist", "a VERY large house").
            core.push(o(Adverb));
            core.push(o(Adjective));
            core.push(r(ht.clone()));
            lexicon.add_pattern_with_purpose(
                &format!("ppred_{sl}_{hl}"), core.clone(), sent.clone());

            // ...plus a trailing prepositional phrase on the predicate noun
            // ("a champion of freedom", "an advocate for women's rights").
            let mut with_pp = core;
            with_pp.push(r(Preposition));
            with_pp.push(o(Determiner));
            with_pp.push(o(Adjective));
            with_pp.push(r(NounSg));
            lexicon.add_pattern_with_purpose(
                &format!("ppred_{sl}_{hl}_pp"), with_pp, sent.clone());
        }
    }
}
