// patterns/negative_inversion.rs - Subject-auxiliary inversion triggered by a
// fronted negative or restrictive adverbial.
// "Rarely do we agree", "Never did he agree", "Never have I lied",
// "Never has she lied", "Seldom is he wrong", "Not only did he come".
//
// Tagging notes: the inverted "auxiliary" do/does/did and have/has resolve to
// their lexical verb tags (do→VerbPl, did→VerbPast, have→VerbPl, has→VerbSg), not
// to Auxiliary. The fronted negative adverb (never/rarely/seldom/not) precedes the
// subject, so it carries no agreement weight. Do-support frames keep a plural
// subject so the trailing base verb passes the agreement check (after "did", the
// past-tense exemption applies, so any subject is fine). All are COMPLETE
// SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // DO-SUPPORT INVERSION (present): "Rarely do we agree"
    // (plural subject required for the bare verb to agree)
    // =========================================================

    lexicon.add_pattern_with_purpose("neginv_adv_do_subj_verb", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_do_subj_verb_adv", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPl), r(Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_do_subj_verb_det_noun", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // DID-SUPPORT INVERSION (past): "Never did he agree"
    // (past tense is exempt from the agreement check, so any subject works)
    // =========================================================

    lexicon.add_pattern_with_purpose("neginv_adv_did_subj_verb", vec![
        r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_did_subj_verb_det_noun", vec![
        r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_did_det_noun_verb", vec![
        r(Adverb), r(VerbPast), r(Determiner), r(NounSg), r(VerbPl),
    ], s.clone());

    // =========================================================
    // PERFECT INVERSION: "Never have I lied", "Never has she lied"
    // (have/has precede the subject, so they carry no agreement weight)
    // =========================================================

    lexicon.add_pattern_with_purpose("neginv_adv_have_subj_pp", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_has_subj_pp", vec![
        r(Adverb), r(VerbSg), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_have_subj_pp_det_noun", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // perfect inversion with a bare/quantified object: "Never have I seen such
    // things", "Never had he met such people" ("such" tags as an Adverb here).
    lexicon.add_pattern_with_purpose("neginv_adv_have_subj_pp_noun", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast), r(NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_have_subj_pp_adv_noun", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast), r(Adverb), r(NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_has_subj_pp_adv_noun", vec![
        r(Adverb), r(VerbSg), r(PronounSubj), r(VerbPast), r(Adverb), r(NounPl),
    ], s.clone());

    // =========================================================
    // COPULA INVERSION: "Seldom is he wrong", "Rarely is it easy"
    // (the copula precedes the subject, so agreement is not checked here)
    // =========================================================

    lexicon.add_pattern_with_purpose("neginv_adv_be_subj_adj", vec![
        r(Adverb), r(VerbBe), r(PronounSubj), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_adv_be_subj_det_noun", vec![
        r(Adverb), r(VerbBe), r(PronounSubj), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // "NOT ONLY ..." — two fronted adverbs + inversion
    // "Not only did he come", "Not only have they left", "Not only is he late"
    // =========================================================

    lexicon.add_pattern_with_purpose("neginv_notonly_did_subj_verb", vec![
        r(Adverb), r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_notonly_have_subj_pp", vec![
        r(Adverb), r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("neginv_notonly_be_subj_adj", vec![
        r(Adverb), r(Adverb), r(VerbBe), r(PronounSubj), r(Adjective),
    ], s);
}
