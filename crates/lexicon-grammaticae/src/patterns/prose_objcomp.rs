// patterns/prose_objcomp.rs - Object-complement clauses with a bare predicate
// noun ("the people elected him president", "the senate named the man chairman",
// "they appointed her treasurer").
//
// Frame: subject + VerbPast + object + bare-noun complement. The complement is an
// ARTICLE-LESS noun naming the role/title the object is made into — distinct from
// the ditransitive frame (prose_ditransitive), whose direct object keeps its
// determiner. A pronoun-subject version already validated ("they elected him
// president"); the gap was every non-pronoun subject ("the people elected him
// president" — a determiner+noun subject found no pattern).
//
// Past tense only, so the agreement walk adds no gating and the instances are
// generator-satisfiable.

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::r;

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

    // The object made into the role: a pronoun ("him") or a determined noun
    // ("the man"). A possessive-determiner reading of "her"/"his" before the
    // complement noun is handled by the ditransitive frame, not here.
    let objects: &[(&str, &[WordType])] = &[
        ("pron", &[PronounObj]),
        ("detsg", &[Determiner, NounSg]),
        ("name", &[ProperNoun]),
    ];

    // The bare predicate-noun complement: a common noun ("president") or a proper
    // noun title.
    let complements: &[(&str, WordType)] = &[("noun", NounSg), ("proper", ProperNoun)];

    for (sl, ss) in subjects {
        for (ol, os) in objects {
            for (cl, ct) in complements {
                let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
                s.push(r(VerbPast));
                s.extend(os.iter().map(|t| r(t.clone())));
                s.push(r(ct.clone()));
                lexicon.add_pattern_with_purpose(
                    &format!("pobjcomp_{sl}_obj{ol}_c{cl}"), s, sent.clone());
            }
        }
    }
}
