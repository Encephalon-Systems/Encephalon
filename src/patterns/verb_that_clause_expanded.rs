// patterns/verb_that_clause_expanded.rs - communication/cognition verb + "that"-clause.
// "I think that he left", "She knows that it works", "We hope that she wins",
// "The teacher said that the test was hard".
//
// Tagging notes: "that" → Conjunction introducing a finite complement clause; the
// matrix verb carries agreement. Broadens coverage with det+noun matrix subjects and
// object-bearing embedded clauses. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // det+noun matrix subject + that-clause
    lexicon.add_pattern_with_purpose("vthat_detnoun_vsg_that_subj_vpast", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_detnoun_vpast_that_subj_vpast", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_detnounpl_vpl_that_subj_vsg", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // matrix subject pronoun + embedded clause with object
    lexicon.add_pattern_with_purpose("vthat_subj_vpl_that_subj_vpast_obj", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_subj_vsg_that_subj_vsg_obj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_subj_vpast_that_subj_vpast_obj", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // embedded copular clause
    lexicon.add_pattern_with_purpose("vthat_subj_vsg_that_subj_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_subj_vpast_that_detnoun_be_adj", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_detnoun_vpast_that_detnoun_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // embedded clause with auxiliary
    lexicon.add_pattern_with_purpose("vthat_subj_vpl_that_subj_aux_vbase", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_subj_vsg_that_subj_aux_vbase", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // embedded clause with det+noun subject
    lexicon.add_pattern_with_purpose("vthat_subj_vpl_that_detnoun_vpast", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("vthat_subj_vsg_that_detnoun_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbSg),
    ], s);
}
