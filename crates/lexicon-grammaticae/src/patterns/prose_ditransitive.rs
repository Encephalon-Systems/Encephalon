// patterns/prose_ditransitive.rs - Double-object (ditransitive) clauses.
//
// Biographical/legal prose constantly gives a verb two objects — an indirect
// (recipient) object then a direct (theme) object: "the law gave women the
// vote", "he gave slaves their freedom", "Congress granted citizens equal
// rights", "she sent supporters a letter". The base transitive frames stop at a
// single object, and prose_coord only handles a *coordinated* object, so a clause
// with a BARE-plural recipient ("gave women the vote") had no pattern: the bare
// NounPl indirect object plus a following determined NP fell through.
//
// Frame: subject + VerbPast + indirect-object + direct-object. Past tense only,
// so the agreement walk imposes no extra gating and every enumerated instance is
// generator-satisfiable (mirrors the single-object psvo frames in prose_extra).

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

    // Indirect (recipient) object shapes. The bare NounPl is the gap-filler
    // ("gave women the vote"); the determined and pronoun forms round it out.
    let indirect: &[(&str, &[WordType])] = &[
        ("plio", &[NounPl]),
        ("detsg", &[Determiner, NounSg]),
        ("detpl", &[Determiner, NounPl]),
        ("pron", &[PronounObj]),
        ("name", &[ProperNoun]),
        ("sgio", &[NounSg]),
    ];

    // Direct (theme) object head — a determined noun phrase, determiner required
    // (so a bare-noun direct object cannot fuse with the recipient), adjective
    // optional ("their freedom", "a letter", "equal rights", "the vote").
    let do_heads: &[(&str, WordType)] = &[("sg", NounSg), ("pl", NounPl)];

    for (sl, ss) in subjects {
        for (il, io) in indirect {
            for (dl, dh) in do_heads {
                let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
                s.push(r(VerbPast));
                s.extend(io.iter().map(|t| r(t.clone())));
                s.push(r(Determiner));
                s.push(o(Adjective));
                s.push(r(dh.clone()));
                lexicon.add_pattern_with_purpose(
                    &format!("pditr_{sl}_io{il}_do{dl}"), s, sent.clone());
            }
        }
    }
}
