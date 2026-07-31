// patterns/preposition_gerund.rs - Fronted prepositional gerund adjuncts (a
// preposition + -ing clause introducing a main clause).
// "After leaving, he called", "By working hard, she succeeded",
// "Without saying a word, he left", "Before eating, wash your hands",
// "On arriving, they cheered".
//
// Tagging notes: the preposition (after/before/by/on) → Preposition; "without"
// resolves to Adverb; the gerund → VerbIng. The trailing main clause carries its
// own agreement. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // the fronting word: Preposition (after/before/by/on/in) or Adverb (without)
    let heads = [("prep", Preposition), ("adv", Adverb)];
    // the -ing clause body after the gerund
    let bodies: [(&str, Vec<Slot>); 4] = [
        ("bare", vec![]),                                   // After leaving
        ("obj", vec![r(Determiner), r(NounSg)]),            // After reading the book
        ("adv", vec![r(Adverb)]),                           // By working hard (hard→Adverb)
        ("adj", vec![r(Adjective)]),                        // By working hard (hard→Adjective)
    ];
    // the main clause
    let mains: [(&str, Vec<Slot>); 4] = [
        ("subj_vpast", vec![r(PronounSubj), r(VerbPast)]),
        ("subj_vpast_obj", vec![r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)]),
        ("subj_vpl", vec![r(PronounSubj), r(VerbPl)]),
        // "wash your hands" — the imperative verb resolves VerbBase and "your"
        // resolves Determiner (an earlier sig wanted [VerbPl, PronounSubj, …],
        // which no real input produces).
        ("imper", vec![r(VerbBase), r(Determiner), r(NounPl)]),
    ];

    for (hn, ht) in &heads {
        for (bn, body) in &bodies {
            for (mn, main) in &mains {
                let mut slots = vec![r(ht.clone()), r(VerbIng)];
                slots.extend(body.iter().cloned());
                slots.extend(main.iter().cloned());
                lexicon.add_pattern_with_purpose(
                    &format!("prepg_{}_{}_{}", hn, bn, mn), slots, s.clone());
            }
        }
    }
}
