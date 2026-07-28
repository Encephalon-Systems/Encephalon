// patterns/wh_infinitive_complements.rs - "know how to <VP>" with a complement.
//
// The bare case already validated: "they know how to swim", "they know what to
// do". What was missing is the infinitive taking ANY complement of its own —
// every one of these rejected before this module:
//
//     They know how to keep it.
//     He learned how to drive a car.
//     They know how to keep it real.
//     She knows how to keep the house clean.
//
// So the gap was never the wh-infinitive frame itself, only its transitive and
// object-complement variants.
//
// TAGS. Three of these are counter-intuitive and are exactly why the frames
// were missing; each is quoted from examples/probe_list.rs rather than guessed:
//
//   * infinitival "to" resolves Preposition (as everywhere else in this engine);
//   * in "keep it real" the pronoun "it" resolves PronounSubj, NOT PronounObj —
//     it is the subject of the small clause "it real", so both readings appear
//     below and they are different frames;
//   * a post-object adjective often resolves VerbBase ("make it BETTER", "keep
//     the house CLEAN"), so the object-complement frames end in VerbBase rather
//     than Adjective.
//
// AGREEMENT is left to the matcher: singular subjects pair with VerbSg, plural
// and pronoun subjects with VerbPl, and VerbPast is number-neutral.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // Subject + matrix verb, split by the number the verb must agree with.
    let heads_sg: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg), r(VerbSg)],       // the boy knows
        vec![r(PronounSg3), r(VerbSg)],                  // he knows
    ];
    let heads_pl: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj), r(VerbPl)],                 // they know
        vec![r(Determiner), r(NounPl), r(VerbPl)],       // the boys know
    ];
    let heads_past: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj), r(VerbPast)],               // he learned
        vec![r(Determiner), r(NounSg), r(VerbPast)],     // the boy learned
        vec![r(Determiner), r(NounPl), r(VerbPast)],     // the boys learned
    ];

    // What follows "how to" / "what to".
    let complements: Vec<Vec<Slot>> = vec![
        // transitive: "keep it", "drive a car", "drive cars"
        vec![r(VerbBase), r(PronounObj)],
        vec![r(VerbBase), r(Determiner), r(NounSg)],
        vec![r(VerbBase), r(NounPl)],
        vec![r(VerbBase), r(Determiner), r(Adjective), r(NounSg)],
        // object complement, adjective reading: "keep it real"
        vec![r(VerbBase), r(PronounSubj), r(Adjective)],
        vec![r(VerbBase), r(PronounObj), r(Adjective)],
        // object complement, VerbBase reading: "make it better",
        // "keep the house clean"
        vec![r(VerbBase), r(PronounSubj), r(VerbBase)],
        vec![r(VerbPl), r(PronounSubj), r(VerbBase)],
        vec![r(VerbBase), r(Determiner), r(NounSg), r(VerbBase)],
        vec![r(VerbBase), r(Determiner), r(NounSg), r(Adjective)],
        // with a trailing PP: "drive a car in the city"
        vec![r(VerbBase), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)],
        vec![r(VerbBase), r(PronounObj), r(Preposition), r(Determiner), r(NounSg)],
    ];

    let mut i = 0usize;
    let mut emit = |lexicon: &mut Lexicon, head: &[Slot], comp: &[Slot], i: &mut usize| {
        let mut slots: Vec<Slot> = head.to_vec();
        slots.push(r(QuestionWord)); // how / what / where / when
        slots.push(r(Preposition)); // infinitival "to"
        slots.extend(comp.iter().cloned());
        lexicon.add_pattern_with_purpose(&format!("whinf_{:04}", i), slots, s.clone());
        *i += 1;
    };

    for head in heads_sg.iter().chain(heads_pl.iter()).chain(heads_past.iter()) {
        for comp in &complements {
            emit(lexicon, head, comp, &mut i);
        }
    }
}
