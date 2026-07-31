// patterns/relative_clauses_expanded.rs - Restrictive relative clauses headed by
// who / which / whose / where / when, embedded in a full sentence.
// "The man who lives here is kind", "The man who called was angry",
// "The house where I lived is old", "The man whose dog barked is angry".
//
// Tagging/agreement notes (these shape the slot choices):
//   * "who" resolves to a subject pronoun in this position, while where/when/whose
//     resolve to question words.
//   * The matcher's agreement walk locks onto the head noun as the subject, so a
//     relative clause whose own verb is present-tense plural would clash with a
//     singular head. We therefore use a present singular verb for subject relatives
//     (which agrees with the singular head) and a past-tense verb for the
//     where/when/whose relatives (past tense is exempt from the agreement check).
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // Singular head noun phrase: "the man ...".
    let head: Vec<Slot> = vec![r(Determiner), r(NounSg)];

    let rels: Vec<(&str, Vec<Slot>)> = vec![
        // subject relative, present singular: "who lives" (agrees with sg head)
        ("who_vsg", vec![r(PronounSubj), r(VerbSg)]),
        // subject relative, present singular + adverb: "who lives here"
        ("who_vsg_adv", vec![r(PronounSubj), r(VerbSg), r(Adverb)]),
        // subject relative, past: "who called"
        ("who_vpast", vec![r(PronounSubj), r(VerbPast)]),
        // adjunct relative, past: "where I lived", "when we met"
        ("wh_gap_vpast", vec![r(QuestionWord), r(PronounSubj), r(VerbPast)]),
        // possessive relative, past: "whose dog barked"
        ("whose_noun_vpast", vec![r(QuestionWord), r(NounSg), r(VerbPast)]),
    ];

    // Matrix predicates for the singular head subject. The head's agreement is
    // already satisfied (or exempt) by the time these are reached.
    let preds: Vec<(&str, Vec<Slot>)> = vec![
        ("be_adj", vec![r(VerbBe), r(Adjective)]),                       // is angry
        ("be_det_noun", vec![r(VerbBe), r(Determiner), r(NounSg)]),       // is a teacher
        ("vpast", vec![r(VerbPast)]),                                    // left
        ("vpast_det_noun", vec![r(VerbPast), r(Determiner), r(NounSg)]),  // bought a car
        ("vsg_adv", vec![r(VerbSg), r(Adverb)]),                         // works hard
    ];

    for (rname, rel) in &rels {
        for (pname, pred) in &preds {
            let mut slots = head.clone();
            slots.extend(rel.iter().cloned());
            slots.extend(pred.iter().cloned());
            lexicon.add_pattern_with_purpose(
                &format!("relx_{rname}__{pname}"), slots, s.clone());
        }
    }
}
