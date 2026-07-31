// patterns/that_complement.rs - Finite "that"-clause complements of a main verb.
// "I think that he is right", "She said that they agreed",
// "I know that it works", "We believe that she left".
//
// Tagging notes: complementiser "that" resolves to Conjunction. The matrix verb
// is the FIRST finite verb, so the agreement walk checks the matrix subject
// against it (e.g. "I think" → I + VerbPl, "She thinks" → she + VerbSg). The
// embedded subject/verb live after the conjunction and are not re-checked. All
// are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ---- plural / first-person matrix subject + that-clause ----
    // "I think that he is right"
    lexicon.add_pattern_with_purpose("thatc_pl_that_subj_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    // "I know that it works"
    lexicon.add_pattern_with_purpose("thatc_pl_that_subj_vsg", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    // "I believe that she left"
    lexicon.add_pattern_with_purpose("thatc_pl_that_subj_vpast", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "We believe that they are happy"
    lexicon.add_pattern_with_purpose("thatc_pl_that_subj_be_pl_adj", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective),
    ], s.clone());
    // "I think that the man left"
    lexicon.add_pattern_with_purpose("thatc_pl_that_det_noun_vpast", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "I know that the dog is friendly"
    lexicon.add_pattern_with_purpose("thatc_pl_that_det_noun_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    // bare-complement (no "that"): "I think he is right"
    lexicon.add_pattern_with_purpose("thatc_pl_bare_subj_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_pl_bare_subj_vpast", vec![
        r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // ---- third-singular matrix subject ("She thinks that ...") ----
    lexicon.add_pattern_with_purpose("thatc_sg_that_subj_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_sg_that_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_sg_that_subj_vpast", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_sg_that_det_noun_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // ---- past-tense matrix verb ("She said that ...") ----
    lexicon.add_pattern_with_purpose("thatc_past_that_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_past_that_subj_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_past_that_subj_vsg", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_past_that_det_noun_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_past_bare_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // ---- noun-phrase matrix subject ("The teacher said that ...") ----
    lexicon.add_pattern_with_purpose("thatc_npsubj_past_that_subj_vpast", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_npsubj_sg_that_subj_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // ---- "that"-clause as extraposed object with an indirect object ----
    // "I told her that he left"
    lexicon.add_pattern_with_purpose("thatc_tell_obj_that_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thatc_tell_obj_that_subj_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // ---- copular embedded clauses (filled gap from the logs) ----
    // The cases above only allow an *adjective* predicate and a *pronoun*
    // embedded subject. Real sentences also embed a full-NP subject and a
    // prepositional (locative) predicate: "The dog thinks the cat is under the
    // shed", "I think the book is on the table". Generate matrix × embedded-tail
    // × complementiser so both the "that" and bare (zero-complementiser) forms
    // are covered.
    let matrices: [(&str, &[WordType]); 5] = [
        ("pl", &[PronounSubj, VerbPl]),        // "I think …"
        ("sg", &[PronounSubj, VerbSg]),        // "she thinks …"
        ("past", &[PronounSubj, VerbPast]),    // "I thought …"
        ("npsg", &[Determiner, NounSg, VerbSg]),     // "the dog thinks …"
        ("nppast", &[Determiner, NounSg, VerbPast]), // "the dog thought …"
    ];
    let tails: [(&str, &[WordType]); 3] = [
        // "the cat is sick"
        ("np_be_adj", &[Determiner, NounSg, VerbBe, Adjective]),
        // "the cat is under the shed"
        ("np_be_pp", &[Determiner, NounSg, VerbBe, Preposition, Determiner, NounSg]),
        // "it is on the table"
        ("pro_be_pp", &[PronounSubj, VerbBe, Preposition, Determiner, NounSg]),
    ];
    for (mn, mhead) in matrices {
        for (tn, tail) in tails {
            for (cn, comp) in [("bare", None), ("that", Some(WordType::Conjunction))] {
                let mut types: Vec<WordType> = mhead.to_vec();
                if let Some(c) = comp {
                    types.push(c);
                }
                types.extend_from_slice(tail);
                let slots: Vec<_> = types.into_iter().map(r).collect();
                let name = format!("thatc_cop_{}_{}_{}", mn, cn, tn);
                lexicon.add_pattern_with_purpose(&name, slots, s.clone());
            }
        }
    }
}
