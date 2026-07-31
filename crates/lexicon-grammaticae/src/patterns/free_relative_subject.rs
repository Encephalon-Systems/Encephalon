// patterns/free_relative_subject.rs - free (headless) relative clauses as subject.
// "What he said was true", "What you need is rest", "Whoever comes is welcome",
// "What matters most is effort".
//
// Tagging notes: fronted "what" → QuestionWord (but here it heads a nominal, not a
// question); "whoever" → NounSg. The free relative is the subject of a copular or
// lexical matrix verb. All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    // A free relative headed by "what" begins with a wh-word, so the validator routes
    // it through the question matcher; these patterns are registered as Question so
    // they are found there (they are nonetheless declarative sentences).
    let q = PatternPurpose::Question;
    use WordType::*;

    // "What SUBJ VERB is/was COMPLEMENT"
    lexicon.add_pattern_with_purpose("freerel_what_subj_vpast_be_adj", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPast), r(VerbBe), r(Adjective),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vpast_be_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPast), r(VerbBe), r(NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vsg_be_adj", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe), r(Adjective),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vsg_be_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe), r(NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vpl_be_adj", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(Adjective),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vpast_be_det_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPast), r(VerbBe), r(Determiner), r(NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vpl_be_det_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(Determiner), r(NounSg),
    ], q.clone());

    // "What VERBs is ..." (no overt subject inside: "What matters is effort")
    lexicon.add_pattern_with_purpose("freerel_what_vsg_be_noun", vec![
        r(QuestionWord), r(VerbSg), r(VerbBe), r(NounSg),
    ], q.clone());
    // "What VERBs OBJ is ..." ("What annoys me is noise")
    lexicon.add_pattern_with_purpose("freerel_what_vsg_obj_be_noun", vec![
        r(QuestionWord), r(VerbSg), r(PronounObj), r(VerbBe), r(NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_vsg_obj_be_adj", vec![
        r(QuestionWord), r(VerbSg), r(PronounObj), r(VerbBe), r(Adjective),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_vsg_adv_be_noun", vec![
        r(QuestionWord), r(VerbSg), r(Adverb), r(VerbBe), r(NounSg),
    ], q.clone());

    // "Whoever VERBs is/gets COMPLEMENT" (whoever → NounSg)
    lexicon.add_pattern_with_purpose("freerel_whoever_vsg_be_adj", vec![
        r(NounSg), r(VerbSg), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("freerel_whoever_vsg_be_noun", vec![
        r(NounSg), r(VerbSg), r(VerbBe), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("freerel_whoever_vsg_vsg_det_noun", vec![
        r(NounSg), r(VerbSg), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("freerel_whoever_vpast_be_adj", vec![
        r(NounSg), r(VerbPast), r(VerbBe), r(Adjective),
    ], s.clone());

    // "What SUBJ VERB OBJECT" as fronted topic + matrix
    lexicon.add_pattern_with_purpose("freerel_what_subj_vsg_vsg_pronobj", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbSg), r(PronounObj),
    ], q.clone());
    lexicon.add_pattern_with_purpose("freerel_what_subj_vpl_be_adj2", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(Adjective),
    ], q);
}
