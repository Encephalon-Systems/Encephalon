// patterns/declarative_question.rs - rising-intonation declarative questions.
//   "You are coming?"
//   "You are ready?"
//   "He left already?"
//
// These mirror ordinary statement word order but end in "?", so the validator
// routes them through the question matcher. Without a Question-purpose twin of
// the statement frame they would otherwise fail despite being valid English.
// QUESTIONS.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let q = PatternPurpose::Question;
    use WordType::*;

    // "You are coming?" (subject + be + progressive)
    lexicon.add_pattern_with_purpose("declq_subj_be_ving", vec![
        r(PronounSubj), r(VerbBe), r(VerbIng),
    ], q.clone());
    // "You are ready?" (subject + be + predicate adjective)
    lexicon.add_pattern_with_purpose("declq_subj_be_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective),
    ], q.clone());
    // "You are a doctor?" (subject + be + predicate nominal)
    lexicon.add_pattern_with_purpose("declq_subj_be_det_n", vec![
        r(PronounSubj), r(VerbBe), r(Determiner), r(NounSg),
    ], q.clone());
    // "He left already?" (subject + past + adverb)
    lexicon.add_pattern_with_purpose("declq_subj_vpast_adv", vec![
        r(PronounSubj), r(VerbPast), r(Adverb),
    ], q.clone());
    // "You want this?" (subject + present + object determiner/pronoun)
    lexicon.add_pattern_with_purpose("declq_subj_vpl_det", vec![
        r(PronounSubj), r(VerbPl), r(Determiner),
    ], q);
}
