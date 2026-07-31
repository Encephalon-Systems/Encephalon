// patterns/reverse_pseudo_cleft.rs - Reverse wh-cleft (the focus precedes the
// "what"-clause): "X is what ...".
// "Rest is what I need", "Time is what we lack", "This is what I meant",
// "Money is what they want".
//
// Tagging notes: because "what" is NOT sentence-initial here, the validator does
// NOT force the question route, so these register as ordinary Sentences. Mid-clause
// "what" resolves to QuestionWord. The matrix copula agrees with the (singular)
// focus noun. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // bare-noun focus: "Rest is what I need"
    lexicon.add_pattern_with_purpose("revcleft_noun_be_what_subj_vpl", vec![
        r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("revcleft_noun_be_what_subj_vbase", vec![
        r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("revcleft_noun_be_what_subj_vsg", vec![
        r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("revcleft_noun_be_what_subj_vpast", vec![
        r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // pronoun/demonstrative focus: "This is what I meant"
    lexicon.add_pattern_with_purpose("revcleft_pron_be_what_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("revcleft_pron_be_what_subj_vpl", vec![
        r(PronounSubj), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("revcleft_det_pron_be_what_subj_vpast", vec![
        r(Determiner), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // determiner + noun focus: "The truth is what matters"
    lexicon.add_pattern_with_purpose("revcleft_det_noun_be_what_vsg", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(QuestionWord), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("revcleft_det_noun_be_what_subj_vpl", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // focus + be + what + subject + verb + object
    lexicon.add_pattern_with_purpose("revcleft_noun_be_what_subj_vpl_obj", vec![
        r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // "what"-route guard: also register as a plain noun + copular clause where the
    // focus is a determiner+noun and the relative subject is 3rd-person.
    lexicon.add_pattern_with_purpose("revcleft_noun_be_what_subj_vbase_obj", vec![
        r(NounSg), r(VerbBe), r(QuestionWord), r(PronounSubj), r(VerbBase), r(Determiner), r(NounSg),
    ], s);
}
