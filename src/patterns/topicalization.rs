// patterns/topicalization.rs - object/complement fronting (topicalization).
//   "That movie, I really liked."
//   "That movie, I liked."
//   "This book, she wrote."
//
// The object is fronted for emphasis ahead of the subject; the comma is dropped
// by the tokenizer, so the fronted NP sits directly before the subject pronoun.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "That movie, I really liked." (fronted NP, subject, adverb, past verb)
    lexicon.add_pattern_with_purpose("topic_detn_subj_adv_vpast", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(Adverb), r(VerbPast),
    ], s.clone());
    // "That movie, I liked." (no intervening adverb)
    lexicon.add_pattern_with_purpose("topic_detn_subj_vpast", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s);
    // NOTE: a present-tense twin (".. I really like.") is intentionally omitted:
    // the matcher's agreement-walk pairs the fronted singular NP with the plural
    // verb and rejects the (spurious) number mismatch, so such a pattern can
    // never validate. Past tense is number-neutral, so it works.
}
