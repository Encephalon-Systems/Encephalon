// patterns/phrasal_prepositional.rs - Three-part phrasal-prepositional verbs:
// verb + particle + preposition + object.
// "I look forward to it", "She put up with him", "We came up with a plan",
// "They ran out of money", "He looks down on us", "I keep up with the news".
//
// Tagging notes: the particle (forward/up/out/down/on) resolves variously to
// VerbBase, VerbPl, or Adverb depending on context, and the preposition
// (to/with/of/on) → Preposition. The frame crosses each plausible {finite-verb
// form} × {particle tag} × {object realization} so it matches whichever tags the
// resolver assigns. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // finite verb forms for the head verb (name, tag)
    let verbs = [("vpl", VerbPl), ("vsg", VerbSg), ("vbase", VerbBase), ("vpast", VerbPast)];
    // particle taggings observed from the resolver
    let particles = [("pbase", VerbBase), ("ppl", VerbPl), ("padv", Adverb)];
    // object realizations after the preposition
    // A preposition takes an OBJECT, so the pronoun object is realized as an
    // object pronoun ("look forward to it/them"). An earlier "pronsubj" variant
    // rested on a false premise — that a case-ambiguous "it" tags PronounSubj
    // after a preposition — but the resolver tags a post-prepositional "it" as
    // PronounObj, so that variant matched only the ungrammatical "look forward to
    // they", which the validator's preposition-object-case check now rejects.
    // Dropped: the "pron" variant already covers the real "…to it".
    let objects: [(&str, Vec<Slot>); 3] = [
        ("pron", vec![r(PronounObj)]),
        ("detnoun", vec![r(Determiner), r(NounSg)]),
        ("noun", vec![r(NounSg)]),
    ];

    for (vn, vt) in &verbs {
        for (pn, pt) in &particles {
            for (on, obj) in &objects {
                let mut slots = vec![r(PronounSubj), r(vt.clone()), r(pt.clone()), r(Preposition)];
                slots.extend(obj.iter().cloned());
                lexicon.add_pattern_with_purpose(
                    &format!("phrprep_{}_{}_{}", vn, pn, on), slots, s.clone());
            }
        }
    }
}
