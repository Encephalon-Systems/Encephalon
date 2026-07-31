// patterns/provided_that_clause.rs - conditional "provided/providing (that) SUBJ ..." clauses.
//   "Provided that you agree, we proceed." / "Providing that it rains, we cancel."
//
// Tagging: "provided"/"providing" -> Conjunction, optional "that" -> Conjunction,
// then a finite clause, then the main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("ptc_provided_that_subj_vpl_subj_vbase", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ptc_provided_that_subj_vsg_subj_aux_base", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ptc_provided_that_subj_be_adj_subj_aux_base", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ptc_provided_subj_vpl_subj_vbase", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ptc_provided_that_detnoun_vsg_subj_aux", vec![
        r(Conjunction), r(Conjunction), r(Determiner), r(NounSg), r(VerbSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ptc_provided_that_subj_vpl_obj_subj_vbase", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // clause-final: "We proceed provided that you agree"
    lexicon.add_pattern_with_purpose("ptc_subj_vbase_provided_that_subj_vpl", vec![
        r(PronounSubj), r(VerbBase), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ptc_subj_aux_base_provided_that_subj_vpl", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s);
}
