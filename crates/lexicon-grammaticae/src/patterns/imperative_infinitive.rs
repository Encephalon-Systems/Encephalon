// patterns/imperative_infinitive.rs - Imperatives with a to-infinitive.
//
// "Remind me to call John tomorrow.", "Ask him to leave.", "Try to sleep.",
// "Remember to call Mom." — every one of these REJECTED: imperatives had object
// and PP shapes but no to-infinitive at all, and the clause peel that rescues
// the declarative twins ("You should remind me to eat lunch") re-checks only
// Sentence-purpose patterns, never an imperative Fragment. Found by talking to
// Lexi, whose own reminder feature is phrased exactly this way.
//
// Fragment purpose, like every imperative (patterns/imperative.rs). The verb
// is enumerated in BOTH forms an imperative verb resolves to (VerbPl, VerbBase
// — `remind` is base-primary), since a slot names one type. The object is
// limited to pronoun and nominal shapes rather than a NounPhrase sub-slot, and
// the case of a pronoun object is the validator's to judge.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::{o, r};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let verbs = [VerbPl, VerbBase];
    let objects: Vec<(&str, Vec<Slot>)> = vec![
        ("none", vec![]),
        ("pron", vec![r(PronounObj)]),
        // "it"/"you" are case-neutral and resolve as SUBJECT pronouns; the
        // wrong-case ones ("Ask he to leave") are refused by the validator's
        // `check_imperative_subject_pronoun_object`, not by the shape.
        ("pron_neutral", vec![r(PronounSubj)]),
        ("name", vec![r(ProperNoun)]),
        ("det_sg", vec![r(Determiner), o(Adjective), r(NounSg)]),
        ("det_pl", vec![r(Determiner), o(Adjective), r(NounPl)]),
    ];
    let tails: Vec<(&str, Vec<Slot>)> = vec![
        ("none", vec![]),
        ("pron", vec![r(PronounObj)]),
        ("name", vec![r(ProperNoun)]),
        ("sg", vec![o(Determiner), o(Adjective), r(NounSg)]),
        ("pl", vec![o(Determiner), o(Adjective), r(NounPl)]),
    ];
    // "Give it to me." / "Put the book on the table." — an object and then
    // a prepositional phrase. Also never had a shape: imperative.rs covers a
    // bare PP ("Go to the store") and a bare object, not both. Found as the
    // control for the infinitive frames, which share the Preposition slot.
    let pp_objects: Vec<(&str, Vec<Slot>)> = vec![
        ("pron", vec![r(PronounObj)]),
        ("pron_neutral", vec![r(PronounSubj)]),
        ("name", vec![r(ProperNoun)]),
        ("sg", vec![r(Determiner), o(Adjective), r(NounSg)]),
        ("pl", vec![r(Determiner), o(Adjective), r(NounPl)]),
        // A bare plural: "Tell me about DOGS", "a story about dogs".
        ("bare_pl", vec![o(Adjective), r(NounPl)]),
    ];
    for (vi, verb) in verbs.iter().enumerate() {
        for (oname, object) in objects.iter().filter(|(n, _)| *n != "none") {
            for (pname, pp) in &pp_objects {
                let mut slots = vec![r(verb.clone())];
                slots.extend(object.iter().cloned());
                slots.push(r(Preposition));
                slots.extend(pp.iter().cloned());
                slots.push(o(Adverb));
                let name = format!("imp_pp_v{vi}_{oname}_{pname}");
                lexicon.add_pattern_with_purpose(&name, slots, PatternPurpose::Fragment);
            }
        }
    }
    // "Give me a book for John.", "Tell me a story about dogs.", "Show me
    // the way to the park.", "Give me the book now." — the DOUBLE object with
    // a prepositional phrase or an adverb after it. Only the bare "Give me a
    // book." had a shape. The PP may also close on a MENTIONED adjective:
    // "Give me a synonym for big." (found talking to Lexi).
    let indirect: Vec<(&str, Vec<Slot>)> = vec![
        ("pron", vec![r(PronounObj)]),
        ("name", vec![r(ProperNoun)]),
    ];
    let direct: Vec<(&str, Vec<Slot>)> = vec![
        ("sg", vec![r(Determiner), o(Adjective), r(NounSg)]),
        ("pl", vec![r(Determiner), o(Adjective), r(NounPl)]),
        ("num", vec![r(Number), o(Adjective), r(NounPl)]),
        // "Give me fresh apples." — and "three red apples", where the numeral
        // before an adjective is itself read as one.
        ("adj_pl", vec![r(Adjective), o(Adjective), r(NounPl)]),
    ];
    let mut after: Vec<(String, Vec<Slot>)> = vec![("none".into(), vec![]), ("adv".into(), vec![r(Adverb)])];
    for (pname, pp) in pp_objects.iter().filter(|(n, _)| *n != "pron_neutral") {
        let mut v = vec![r(Preposition)];
        v.extend(pp.iter().cloned());
        v.push(o(Adverb));
        after.push((format!("pp_{pname}"), v));
    }
    after.push(("pp_adj".into(), vec![r(Preposition), r(Adjective)]));
    for (vi, verb) in verbs.iter().enumerate() {
        for (iname, ind) in &indirect {
            for (dname, dir) in &direct {
                for (aname, tail) in &after {
                    let mut slots = vec![r(verb.clone())];
                    slots.extend(ind.iter().cloned());
                    slots.extend(dir.iter().cloned());
                    slots.extend(tail.iter().cloned());
                    let name = format!("imp_dat_v{vi}_{iname}_{dname}_{aname}");
                    lexicon.add_pattern_with_purpose(&name, slots, PatternPurpose::Fragment);
                }
            }
        }
    }
    for (vi, verb) in verbs.iter().enumerate() {
        for (oname, object) in &objects {
            for (ii, inf) in verbs.iter().enumerate() {
                for (tname, tail) in &tails {
                    let mut slots = vec![r(verb.clone())];
                    slots.extend(object.iter().cloned());
                    slots.push(r(Preposition));
                    slots.push(r(inf.clone()));
                    slots.extend(tail.iter().cloned());
                    slots.push(o(Adverb));
                    let name = format!("imp_inf_v{vi}_{oname}_i{ii}_{tname}");
                    lexicon.add_pattern_with_purpose(&name, slots, PatternPurpose::Fragment);
                }
            }
        }
    }
}
