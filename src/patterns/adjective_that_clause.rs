// patterns/adjective_that_clause.rs - "be + adjective + that-clause" (emotive/epistemic).
// "I am glad that you came", "She is sure that it works", "We are afraid that he left",
// "He is confident that they will win".
//
// Tagging notes: copula + Adjective + "that" (Conjunction) + finite clause. The
// adjective licenses a finite complement. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ is ADJ that SUBJ VERBpast"
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_vsg", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_vpl", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_aux_vbase", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_be_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // clause with object
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_vpast_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_vsg_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());

    // det+noun matrix subject
    lexicon.add_pattern_with_purpose("adjthat_detnoun_be_adj_subj_vpast", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_detnoun_be_adj_subj_vsg", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // adverb-graded adjective: "I am very glad that ..."
    lexicon.add_pattern_with_purpose("adjthat_be_adv_adj_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // embedded clause with det+noun subject
    lexicon.add_pattern_with_purpose("adjthat_be_adj_detnoun_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_detnoun_vsg", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());

    // "It is ADJ that ..." extraposed
    lexicon.add_pattern_with_purpose("adjthat_it_be_adj_subj_vsg", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("adjthat_be_adj_subj_vpl_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s);
}
