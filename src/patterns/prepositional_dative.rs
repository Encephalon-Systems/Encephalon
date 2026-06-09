// patterns/prepositional_dative.rs - The prepositional (to/for) dative alternant
// of ditransitive verbs: "give a book TO him" / "buy a gift FOR her".
// "She gave a book to him", "He sent a letter to her",
// "I showed the photo to them", "We bought a gift for her".
//
// Tagging notes: the recipient preposition "to"/"for" → Preposition; the theme is a
// normal object NP. The matrix subject/verb keep their own agreement. (The
// double-object alternant lives in ditransitive.rs.) All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // finite verb forms for the matrix verb
    let verbs = [("vpast", VerbPast), ("vsg", VerbSg), ("vpl", VerbPl)];
    // theme (direct object) realizations
    let themes: [(&str, Vec<Slot>); 3] = [
        ("detnoun", vec![r(Determiner), r(NounSg)]),
        ("detadjnoun", vec![r(Determiner), r(Adjective), r(NounSg)]),
        ("nounpl", vec![r(NounPl)]),
    ];
    // recipient realizations (after the preposition)
    let recips: [(&str, Vec<Slot>); 2] = [
        ("pron", vec![r(PronounObj)]),
        ("detnoun", vec![r(Determiner), r(NounSg)]),
    ];

    for (vn, vt) in &verbs {
        for (tn, theme) in &themes {
            for (rn, recip) in &recips {
                let mut slots = vec![r(PronounSubj), r(vt.clone())];
                slots.extend(theme.iter().cloned());
                slots.push(r(Preposition));
                slots.extend(recip.iter().cloned());
                lexicon.add_pattern_with_purpose(
                    &format!("predat_{}_{}_{}", vn, tn, rn), slots, s.clone());
            }
        }
    }

    // NP-subject variant: "The teacher gave a prize to the winner"
    lexicon.add_pattern_with_purpose("predat_npsubj_past_detnoun_to_detnoun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
