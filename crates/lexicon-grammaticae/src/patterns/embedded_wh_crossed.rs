// patterns/embedded_wh_crossed.rs - the embedded wh-clause, with the matrix and
// the embedded clause varied INDEPENDENTLY.
//
//   "I know where he lives."          "Do you know what my name is?"
//   "Nobody knows what happened."     "Do you remember where we met?"
//
// `embedded_questions.rs` and `embedded_wh_expanded.rs` already cover this
// construction, but they were authored in matched pairs — vpl matrix with a vpl
// embedded verb, vsg with vsg, vpast with vpast. The two clauses have separate
// subjects, so their verb forms are independent; the diagonal of a product is
// not the product. `examples/probe_embedded_wh.rs` is what made that visible:
// "I know what he wants." and "I know where he lives." resolve to IDENTICAL
// tags and used to get opposite verdicts, which no tag listing can explain. The
// first was passing on `trailing_adjunct`, a fallback, rather than on an
// analysis of what it is.
//
// Three dimensions are crossed here, and one shape is new outright:
//
//   * matrix subject   — pronoun, det+noun, or a bare noun ("nobody"),
//   * matrix verb      — present or past, restricted to the forms its subject
//                        can license (a det+noun subject never takes VerbPl),
//   * embedded clause  — subject + any finite predicate, INCLUDING the
//                        subject-GAP case where the wh-word is itself the
//                        embedded subject ("what happened"), which neither
//                        existing module has at all.
//
// Plus the interrogative matrix — "Do you know …" — which is the shape a real
// lexi_test session rejected. Those carry Question purpose, since the sentence
// as a whole is a question even though the embedded clause is not inverted.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

/// A subject shape and the finite verb forms it can license.
///
/// The pairing is the whole point of the table: crossing every subject with
/// every verb form would author "The man know what he wants." as grammatical,
/// which is the kind of over-acceptance the generated corpus cannot see.
fn subjects() -> Vec<(&'static str, Vec<Slot>, Vec<(&'static str, WordType)>)> {
    use WordType::*;
    let present_and_past = vec![("vsg", VerbSg), ("vpast", VerbPast)];
    vec![
        // A subject pronoun is I/you/we/they OR he/she/it, so both present
        // forms are licensed and the matcher's agreement walk settles which.
        (
            "pron",
            vec![r(PronounSubj)],
            vec![("vpl", VerbPl), ("vsg", VerbSg), ("vpast", VerbPast)],
        ),
        ("detnoun", vec![r(Determiner), r(NounSg)], present_and_past.clone()),
        // A bare singular noun subject: "Nobody knows …", "Everyone sees …".
        ("noun", vec![r(NounSg)], present_and_past),
    ]
}

/// The predicates an embedded clause can carry after its own subject.
fn embedded_predicates() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("vsg", vec![r(VerbSg)]),
        ("vpl", vec![r(VerbPl)]),
        ("vpast", vec![r(VerbPast)]),
        ("be", vec![r(VerbBe)]),
        ("be_adj", vec![r(VerbBe), r(Adjective)]),
        ("be_ving", vec![r(VerbBe), r(VerbIng)]),
        ("modal_v", vec![r(Auxiliary), r(VerbPl)]),
    ]
}

/// Embedded subjects. A det+noun subject is singular, so it takes only the
/// predicates a singular subject licenses — filtered below by name.
fn embedded_subjects() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("pron", vec![r(PronounSubj)]),
        ("detnoun", vec![r(Determiner), r(NounSg)]),
    ]
}

/// Predicates for the SUBJECT-GAP case, where the wh-word is the embedded
/// subject: "what happened", "who left", "what is wrong". A gapped clause has
/// no overt subject to agree with, so only third-singular and past forms.
fn gapped_predicates() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("vsg", vec![r(VerbSg)]),
        ("vpast", vec![r(VerbPast)]),
        ("be_adj", vec![r(VerbBe), r(Adjective)]),
    ]
}

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;
    let q = PatternPurpose::Question;

    // ---- declarative matrix: <subject> <verb> wh <embedded clause> ----------
    for (subj_name, subj, verbs) in subjects() {
        for (mv_name, mv) in &verbs {
            let head: Vec<Slot> = subj
                .iter()
                .cloned()
                .chain(std::iter::once(r(mv.clone())))
                .chain(std::iter::once(r(QuestionWord)))
                .collect();

            for (es_name, es) in embedded_subjects() {
                for (ep_name, ep) in embedded_predicates() {
                    // A det+noun embedded subject is singular: skip the plural
                    // form rather than authoring "I know what the man want."
                    if es_name == "detnoun" && ep_name == "vpl" {
                        continue;
                    }
                    let mut slots = head.clone();
                    slots.extend(es.iter().cloned());
                    slots.extend(ep.iter().cloned());
                    lexicon.add_pattern_with_purpose(
                        &format!("embwhx_{subj_name}_{mv_name}_wh_{es_name}_{ep_name}"),
                        slots,
                        s.clone(),
                    );
                }
            }

            // subject-gap: the wh-word IS the embedded subject.
            for (gp_name, gp) in gapped_predicates() {
                let mut slots = head.clone();
                slots.extend(gp.iter().cloned());
                lexicon.add_pattern_with_purpose(
                    &format!("embwhx_{subj_name}_{mv_name}_whgap_{gp_name}"),
                    slots,
                    s.clone(),
                );
            }
        }
    }

    // ---- interrogative matrix: do/did + subject + verb + wh + clause --------
    // "Do you know what my name is?", "Did she say where he went?"
    // The do-operator carries the tense, so the matrix verb is always the base
    // form (VerbPl here, the tag a bare stem resolves to).
    for (do_name, do_form) in [("do", VerbPl), ("did", VerbPast)] {
        for (es_name, es) in embedded_subjects() {
            for (ep_name, ep) in embedded_predicates() {
                if es_name == "detnoun" && ep_name == "vpl" {
                    continue;
                }
                let mut slots = vec![
                    r(do_form.clone()),
                    r(PronounSubj),
                    r(VerbPl),
                    r(QuestionWord),
                ];
                slots.extend(es.iter().cloned());
                slots.extend(ep.iter().cloned());
                lexicon.add_pattern_with_purpose(
                    &format!("embwhq_{do_name}_pron_wh_{es_name}_{ep_name}"),
                    slots,
                    q.clone(),
                );
            }
        }
        for (gp_name, gp) in gapped_predicates() {
            let mut slots = vec![r(do_form.clone()), r(PronounSubj), r(VerbPl), r(QuestionWord)];
            slots.extend(gp.iter().cloned());
            lexicon.add_pattern_with_purpose(
                &format!("embwhq_{do_name}_pron_whgap_{gp_name}"),
                slots,
                q.clone(),
            );
        }
    }
}
