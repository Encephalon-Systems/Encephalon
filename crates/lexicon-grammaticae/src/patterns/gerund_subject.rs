// patterns/gerund_subject.rs - Gerund (-ing) phrases as the subject of a clause.
// "Swimming is healthy", "Reading is a hobby", "Smoking causes cancer",
// "Swimming every morning is healthy", "Reading books is useful".
// The -ing form heads a noun phrase in subject position. All are COMPLETE
// SENTENCES (a gerund subject is grammatically singular).

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // bare gerund subject + copular predicate
    lexicon.add_pattern_with_purpose("gsubj_be_adj", vec![
        r(VerbIng), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_be_adv_adj", vec![
        r(VerbIng), r(VerbBe), r(Adverb), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_be_det_noun", vec![
        r(VerbIng), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_be_det_adj_noun", vec![
        r(VerbIng), r(VerbBe), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    // bare gerund subject + lexical predicate
    lexicon.add_pattern_with_purpose("gsubj_vsg_noun", vec![
        r(VerbIng), r(VerbSg), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_vsg_det_noun", vec![
        r(VerbIng), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_vsg_obj_adj", vec![
        r(VerbIng), r(VerbSg), r(PronounObj), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_vsg_noun_pl", vec![
        r(VerbIng), r(VerbSg), r(NounPl),
    ], s.clone());

    // gerund subject taking its own object ("Reading books is useful"). The
    // matcher recognises a clause-initial gerund as a singular subject, so the
    // object noun is no longer mistaken for the subject of the copula.
    lexicon.add_pattern_with_purpose("gsubj_obj_pl_be_adj", vec![
        r(VerbIng), r(NounPl), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_obj_sg_be_adj", vec![
        r(VerbIng), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_obj_pl_be_det_noun", vec![
        r(VerbIng), r(NounPl), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_obj_pl_vsg_noun", vec![
        r(VerbIng), r(NounPl), r(VerbSg), r(NounSg),
    ], s.clone());

    // gerund subject with a temporal/locative modifier
    lexicon.add_pattern_with_purpose("gsubj_det_noun_be_adj", vec![
        r(VerbIng), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gsubj_prep_det_noun_be_adj", vec![
        r(VerbIng), r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s);
}
