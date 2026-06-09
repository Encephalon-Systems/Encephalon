// patterns/emphatic_do.rs - Emphatic (affirmative) do-support, stressing the truth
// of a positive clause.
// "I do believe you", "They did finish", "She does care about it",
// "We do appreciate it", "He did try hard".
//
// Tagging notes: emphatic "do" → VerbPl, "does" → VerbSg, "did" → VerbPast; the
// stressed lexical verb follows as VerbBase/VerbPl. Agreement is satisfied by the
// do-auxiliary form (or bypassed by the past-tense "did"). All are COMPLETE
// SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "do" (plural / I / you / we / they) + bare verb
    lexicon.add_pattern_with_purpose("emphdo_do_verb_obj", vec![
        r(PronounSubj), r(VerbPl), r(VerbPl), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_do_verb_base_obj", vec![
        r(PronounSubj), r(VerbPl), r(VerbBase), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_do_verb_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_do_verb", vec![
        r(PronounSubj), r(VerbPl), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_do_verb_base", vec![
        r(PronounSubj), r(VerbPl), r(VerbBase),
    ], s.clone());

    // "does" (he / she / it) + bare verb
    lexicon.add_pattern_with_purpose("emphdo_does_verb_obj", vec![
        r(PronounSubj), r(VerbSg), r(VerbBase), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_does_verb_prep_pron", vec![
        r(PronounSubj), r(VerbSg), r(VerbBase), r(Preposition), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_does_verb_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    // "He does try hard" — bare verb + adverbial adjective
    lexicon.add_pattern_with_purpose("emphdo_does_verb_adj", vec![
        r(PronounSubj), r(VerbSg), r(VerbBase), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_does_verb_adv", vec![
        r(PronounSubj), r(VerbSg), r(VerbBase), r(Adverb),
    ], s.clone());

    // "did" (past, any subject) + bare verb
    lexicon.add_pattern_with_purpose("emphdo_did_verb", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_did_verb_adv", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_did_verb_obj", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_did_verb_pron", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(PronounObj),
    ], s.clone());

    // NP subject: "The team did win", "The student does try"
    lexicon.add_pattern_with_purpose("emphdo_np_did_verb", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("emphdo_np_does_verb", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(VerbBase),
    ], s);
}
