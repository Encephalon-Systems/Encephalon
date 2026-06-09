// patterns/now_that_clause.rs - reason/temporal "now that SUBJ ..." clauses.
//   "Now that you are here, we can start."
//   "Now that he has left, we relaxed."
//
// Tagging: "now" -> Adverb, "that" -> Conjunction, then a finite clause, then the
// main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Now that SUBJ be (here/adj), SUBJ aux verb"
    lexicon.add_pattern_with_purpose("nowthat_be_adv_subj_aux_vpl", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adverb), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nowthat_be_adj_subj_aux_vbase", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nowthat_be_adj_subj_vsg", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // "Now that SUBJ VERBed, SUBJ VERBed"
    lexicon.add_pattern_with_purpose("nowthat_subj_past_subj_past", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nowthat_subj_past_subj_aux_vpl", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    // "Now that DET NOUN be adj, SUBJ aux verb"
    lexicon.add_pattern_with_purpose("nowthat_detnoun_be_adj_subj_aux_vpl", vec![
        r(Adverb), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nowthat_subj_have_vpast_subj_past", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nowthat_subj_be_adv_subj_aux_vbase", vec![
        r(Adverb), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adverb), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s);
}
