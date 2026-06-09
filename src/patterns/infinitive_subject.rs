// patterns/infinitive_subject.rs - To-infinitive phrases as the subject.
// "To succeed is difficult", "To win is a goal", "To learn takes time",
// "To read books is useful", "To break the rule is wrong".
// "to" tags as a preposition and the bare verb as VerbPl; an infinitival subject
// is grammatically singular. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // to + verb + copular predicate
    lexicon.add_pattern_with_purpose("infsubj_be_adj", vec![
        r(Preposition), r(VerbPl), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_be_adv_adj", vec![
        r(Preposition), r(VerbPl), r(VerbBe), r(Adverb), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_be_det_noun", vec![
        r(Preposition), r(VerbPl), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_be_det_adj_noun", vec![
        r(Preposition), r(VerbPl), r(VerbBe), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    // to + verb + lexical predicate
    lexicon.add_pattern_with_purpose("infsubj_vsg_noun", vec![
        r(Preposition), r(VerbPl), r(VerbSg), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_vsg_det_noun", vec![
        r(Preposition), r(VerbPl), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());

    // infinitive subject taking its own object
    lexicon.add_pattern_with_purpose("infsubj_det_noun_be_adj", vec![
        r(Preposition), r(VerbPl), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // bare-noun predicate: "To win is everything"
    lexicon.add_pattern_with_purpose("infsubj_be_noun", vec![
        r(Preposition), r(VerbPl), r(VerbBe), r(NounSg),
    ], s.clone());

    // infinitive + bare plural object ("To read books is useful"). The matcher
    // treats the clause-initial to-infinitive as a singular subject, so the
    // object noun is no longer read as the subject of the finite verb.
    lexicon.add_pattern_with_purpose("infsubj_obj_pl_be_adj", vec![
        r(Preposition), r(VerbPl), r(NounPl), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_obj_pl_vsg_noun", vec![
        r(Preposition), r(VerbPl), r(NounPl), r(VerbSg), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_det_noun_vsg_noun", vec![
        r(Preposition), r(VerbPl), r(Determiner), r(NounSg), r(VerbSg), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_obj_be_adj", vec![
        r(Preposition), r(VerbPl), r(PronounObj), r(VerbBe), r(Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("infsubj_adv_be_adj", vec![
        r(Preposition), r(VerbPl), r(Adverb), r(VerbBe), r(Adjective),
    ], s);
}
