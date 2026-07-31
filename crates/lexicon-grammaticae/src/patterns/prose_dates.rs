// patterns/prose_dates.rs - Clauses with date and place adjuncts.
//
// Biographical prose is saturated with dated events: "Walker died in 1830", "He
// died on June 15 1897 in Toronto", "In 1842 Jacobs escaped to the north", "He
// was assassinated in 1965". These never matched: bare years tag as Number (not
// Noun), months tag as ProperNoun, and the base clause frames have no slot for a
// date adjunct at all. This wave enumerates the recurring templates:
//
//   subject + (past | be+past) verb + [object PP] + date PP + [place PP]
//   date PP + subject + [adverb] + (past | be+past) verb + [trailing PP]
//
// A "date PP" is a preposition followed by a year ("in 1830"), a month-day-year
// ("on June 15 1897"), or a month-year ("in September 1838"). A "place PP" is a
// preposition followed by one or two proper-noun place tokens, optionally split
// by a common noun ("in Philadelphia", "in Toronto Canada", "in Charles County
// Maryland"). All are flat slot lists so the corpus generator can instantiate
// each pattern (Number → "three", ProperNoun → a name), keeping the
// every-pattern-has-an-instance ratchet green.

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;

    // Subjects (label, slot types). Same inventory as prose_frames / prose_copular.
    // A bare singular-noun subject ("nsg") is included because many biographical
    // sentences open with a surname that the tagger keeps as a common NounSg
    // (collision-conservatism: "walker", "king", "march" stay common nouns).
    // "Walker died in 1830" must parse with a bare NounSg head.
    let subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
        ("nounpl", &[NounPl]),
    ];

    // Verb cores: simple past ("died") and the be+past passive/copular-event
    // ("was born", "was assassinated", "was elected").
    let verbs: &[(&str, &[WordType])] = &[
        ("past", &[VerbPast]),
        ("pass", &[VerbBe, VerbPast]),
    ];

    // Date-PP shapes.
    let dates: &[(&str, &[WordType])] = &[
        ("yr",  &[Preposition, Number]),                       // in 1830
        ("mdy", &[Preposition, ProperNoun, Number, Number]),   // on June 15 1897
        ("my",  &[Preposition, ProperNoun, Number]),           // in September 1838
    ];

    // Place-PP shapes (plus an empty "none" variant handled separately).
    let places: &[(&str, &[WordType])] = &[
        ("pn",    &[Preposition, ProperNoun]),                       // in Philadelphia
        ("npn",   &[Preposition, NounSg, ProperNoun]),               // in Toronto Canada
        ("pnnpn", &[Preposition, ProperNoun, NounSg, ProperNoun]),   // in Charles County Maryland
    ];

    let push = |lexicon: &mut Lexicon, name: String, slots: Vec<Slot>| {
        lexicon.add_pattern_with_purpose(&name, slots, sent.clone());
    };

    for (sl, ss) in subjects {
        let base: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();

        for (vl, vv) in verbs {
            let mut sv = base.clone();
            sv.extend(vv.iter().map(|t| r(t.clone())));

            for (dl, dd) in dates {
                // (a) subject + verb + date  [+ place]
                {
                    let mut s = sv.clone();
                    s.extend(dd.iter().map(|t| r(t.clone())));
                    push(lexicon, format!("pd_{sl}_{vl}_{dl}"), s.clone());
                    for (pl, pp) in places {
                        let mut s2 = s.clone();
                        s2.extend(pp.iter().map(|t| r(t.clone())));
                        push(lexicon, format!("pd_{sl}_{vl}_{dl}_{pl}"), s2);
                    }
                }
                // (b) subject + verb + object-PP + date [+ place]
                //     "escaped to freedom in 1830", "was convicted of burglary in 1946",
                //     "was born into slavery on June 15 1789 in Charles County Maryland"
                {
                    let mut s = sv.clone();
                    s.push(r(Preposition));
                    s.push(o(Determiner));
                    s.push(o(Adjective));
                    s.push(r(NounSg));
                    s.extend(dd.iter().map(|t| r(t.clone())));
                    push(lexicon, format!("pd_{sl}_{vl}_objpp_{dl}"), s.clone());
                    for (pl, pp) in places {
                        let mut s2 = s.clone();
                        s2.extend(pp.iter().map(|t| r(t.clone())));
                        push(lexicon, format!("pd_{sl}_{vl}_objpp_{dl}_{pl}"), s2);
                    }
                }
            }
        }
    }

    // Fronted date clauses: date PP + subject + [adverb] + verb [+ trailing PP].
    //   "In 1842 Jacobs finally escaped to the north"   (common-noun object)
    //   "In 1864 she traveled to Washington"            (proper-noun object)
    //   "In 1981 he was elected"                        (bare)
    // The trailing object is enumerated by type (none / common noun / proper noun)
    // because an optional slot cannot express a "noun-or-name" alternative.
    let tails: &[(&str, &[WordType])] = &[
        ("bare", &[]),
        ("ppn",  &[Preposition, ProperNoun]),
    ];
    // Fronted patterns use only non-plural subjects. A bare plural noun phrase
    // ("men", "the men") sitting right after a number-laden fronted date is
    // ambiguous with a quantified NP ("1830 men"), and the agreement walk cannot
    // resolve the passive ("In 1830 men were freed"); those instances are not
    // generatable and the construction is marginal in prose anyway.
    let front_subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("detn", &[Determiner, NounSg]),
    ];
    for (dl, dd) in dates {
        let date_slots: Vec<Slot> = dd.iter().map(|t| r(t.clone())).collect();
        for (sl, ss) in front_subjects {
            for (vl, vv) in verbs {
                let mut head: Vec<Slot> = date_slots.clone();
                head.extend(ss.iter().map(|t| r(t.clone())));
                head.push(o(Adverb)); // optional "finally", "later"
                head.extend(vv.iter().map(|t| r(t.clone())));

                // Bare and proper-noun-object tails.
                for (tl, tt) in tails {
                    let mut s = head.clone();
                    s.extend(tt.iter().map(|t| r(t.clone())));
                    push(lexicon, format!("pd_front_{dl}_{sl}_{vl}_{tl}"), s);
                }
                // Common-noun-object tail with optional determiner/adjective.
                let mut s = head.clone();
                s.push(r(Preposition));
                s.push(o(Determiner));
                s.push(o(Adjective));
                s.push(r(NounSg));
                push(lexicon, format!("pd_front_{dl}_{sl}_{vl}_pnoun"), s);
            }
        }
    }
}
