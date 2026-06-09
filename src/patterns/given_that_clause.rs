// patterns/given_that_clause.rs - "given (that)" / "seeing that" reason clauses.
// "Given that he tried we forgive him", "Given the circumstances we agreed",
// "Seeing that it rained we stayed".
//
// Tagging notes: "given" → VerbPast (participial), "that" → Conjunction; the reason
// clause is finite, the matrix clause follows. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Given that SUBJ VERB, SUBJ VERB OBJECT"
    lexicon.add_pattern_with_purpose("given_that_subj_vpast_subj_vbase_obj", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbBase), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_that_subj_vpast_subj_vpast", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_that_subj_vsg_subj_vsg", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_that_subj_vpl_subj_vpl", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_that_subj_be_adj_subj_vpast", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // "Given the NOUN, SUBJ VERB"
    lexicon.add_pattern_with_purpose("given_det_noun_subj_vpast", vec![
        r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_det_noun_subj_vsg", vec![
        r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_det_nounpl_subj_vpast", vec![
        r(VerbPast), r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_det_noun_subj_aux_vbase", vec![
        r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // det+noun matrix subject
    lexicon.add_pattern_with_purpose("given_that_subj_vpast_detnoun_vpast", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_det_noun_detnoun_vpast", vec![
        r(VerbPast), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // matrix with copula
    lexicon.add_pattern_with_purpose("given_that_subj_vpast_subj_be_adj", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_det_noun_subj_be_adj", vec![
        r(VerbPast), r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // matrix with object NP
    lexicon.add_pattern_with_purpose("given_that_subj_vpast_subj_vpast_det_noun", vec![
        r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("given_det_adj_noun_subj_vpast", vec![
        r(VerbPast), r(Determiner), r(Adjective), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s);
}
