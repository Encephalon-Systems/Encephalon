// patterns/pseudo_cleft.rs - Wh-cleft (pseudo-cleft) sentences.
// "What I need is rest", "What she wants is a break", "What he did was leave",
// "What matters is time", "What I like is reading".
// A free relative ("what ...") fills the subject slot, then a copula links it to
// the focused element. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // A wh-cleft opens with "what", so the validator routes it through the
    // question matcher; register these frames under the Question purpose so they
    // are reachable there (they are declarative in meaning, interrogative only in
    // surface form).
    let s = PatternPurpose::Question;
    use WordType::*;

    // =========================================================
    // WHAT + SUBJECT + VERB + BE + NOUN FOCUS
    // "What I need is rest", "What she wants is love"
    // =========================================================

    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vsg_be_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vpast_be_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPast), r(VerbBe), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_noun_pl", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(NounPl),
    ], s.clone());

    // with a determiner on the focus: "What I need is a break"
    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_det_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vsg_be_det_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vpast_be_det_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPast), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    // adjectival focus noun phrase: "What I want is a fresh start"
    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_det_adj_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe),
        r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vsg_be_det_adj_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe),
        r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    // =========================================================
    // INFINITIVE / GERUND / BARE-VERB FOCUS
    // "What I want is to leave", "What he did was leave", "What I like is reading"
    // =========================================================

    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_to_verb", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(Preposition), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vsg_be_to_verb", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe), r(Preposition), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vpast_be_bare_verb", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPast), r(VerbBe), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_gerund", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_subj_vsg_be_gerund", vec![
        r(QuestionWord), r(PronounSubj), r(VerbSg), r(VerbBe), r(VerbIng),
    ], s.clone());

    // gerund focus with its own object: "What I like is reading books"
    lexicon.add_pattern_with_purpose("pcleft_subj_vpl_be_gerund_noun", vec![
        r(QuestionWord), r(PronounSubj), r(VerbPl), r(VerbBe), r(VerbIng), r(NounPl),
    ], s.clone());

    // =========================================================
    // SUBJECTLESS FREE RELATIVE: "What matters is time"
    // =========================================================

    lexicon.add_pattern_with_purpose("pcleft_what_vsg_be_noun", vec![
        r(QuestionWord), r(VerbSg), r(VerbBe), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_what_vsg_be_det_noun", vec![
        r(QuestionWord), r(VerbSg), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_what_vsg_be_adj", vec![
        r(QuestionWord), r(VerbSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // "What matters is time" — verbs like "matters"/"counts" in a free relative
    // are frequently tagged as nouns by the resolver; accept that shape too.
    lexicon.add_pattern_with_purpose("pcleft_what_noun_be_noun", vec![
        r(QuestionWord), r(NounSg), r(VerbBe), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_what_noun_be_adj", vec![
        r(QuestionWord), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_what_noun_be_det_noun", vec![
        r(QuestionWord), r(NounSg), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    // free relative whose verb takes an object pronoun: "What annoys me is noise",
    // "What worries us is the cost". The free-relative verb is frequently tagged
    // NounSg by the resolver (see above), so accept that shape too.
    lexicon.add_pattern_with_purpose("pcleft_what_noun_obj_be_noun", vec![
        r(QuestionWord), r(NounSg), r(PronounObj), r(VerbBe), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_what_noun_obj_be_adj", vec![
        r(QuestionWord), r(NounSg), r(PronounObj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("pcleft_what_noun_obj_be_det_noun", vec![
        r(QuestionWord), r(NounSg), r(PronounObj), r(VerbBe), r(Determiner), r(NounSg),
    ], s);
}
