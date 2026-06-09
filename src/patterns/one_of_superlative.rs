// patterns/one_of_superlative.rs - "one of the + SUPERLATIVE + plural noun" and
// related partitive-superlative frames.
// "She is one of the best students", "It is one of the largest cities",
// "He is one of the few who tried", "This is one of my favorite books".
//
// Tagging notes: "one" → Number, "of" → Preposition, the superlative → Adjective,
// the partitive head noun is plural (NounPl). The matrix copula agrees with the
// singular surface subject. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // "SUBJECT is one of the SUPERLATIVE NOUNS"
    // "She is one of the best students"
    // =========================================================
    lexicon.add_pattern_with_purpose("oneof_pron_be_one_of_det_adj_nounpl", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(Preposition), r(Determiner), r(Adjective), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_pron_be_one_of_det_nounpl", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(Preposition), r(Determiner), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_detnoun_be_one_of_det_adj_nounpl", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Number), r(Preposition), r(Determiner), r(Adjective), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_pron_be_one_of_poss_adj_nounpl", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(Preposition), r(PronounSubj), r(Adjective), r(NounPl),
    ], s.clone());

    // =========================================================
    // "one of the SUPERLATIVE NOUNS" as the SUBJECT
    // "One of the students passed", "One of the cars broke down"
    // (the head "one" is singular → singular verb)
    // =========================================================
    lexicon.add_pattern_with_purpose("oneof_subj_one_of_det_nounpl_vsg", vec![
        r(Number), r(Preposition), r(Determiner), r(NounPl), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_subj_one_of_det_nounpl_vpast", vec![
        r(Number), r(Preposition), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_subj_one_of_det_adj_nounpl_vsg", vec![
        r(Number), r(Preposition), r(Determiner), r(Adjective), r(NounPl), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_subj_one_of_pron_nounpl_vpast", vec![
        r(Number), r(Preposition), r(PronounObj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_subj_one_of_det_nounpl_be_adj", vec![
        r(Number), r(Preposition), r(Determiner), r(NounPl), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // "the SUPERLATIVE + NOUN" predicate (plain superlative, no partitive)
    // "She is the best student", "It is the largest city"
    // =========================================================
    lexicon.add_pattern_with_purpose("oneof_pron_be_det_adj_noun", vec![
        r(PronounSubj), r(VerbBe), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_detnoun_be_det_adj_noun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());

    // =========================================================
    // "one of the NOUNS + relative clause"
    // "He is one of the few who tried"
    // =========================================================
    lexicon.add_pattern_with_purpose("oneof_pron_be_one_of_det_adj_who_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(Preposition), r(Determiner), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_pron_be_one_of_det_nounpl_who_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(Preposition), r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // numeric partitive: "Two of the boys left"
    lexicon.add_pattern_with_purpose("oneof_subj_num_of_det_nounpl_vpast", vec![
        r(Number), r(Preposition), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());

    // =========================================================
    // Sentence-initial "One" resolves to an Adjective (not Number), so the
    // subject-position partitive needs Adjective-led variants too.
    // "One of the students passed", "One of the cars is red"
    // =========================================================
    lexicon.add_pattern_with_purpose("oneof_adj_of_det_nounpl_vpast", vec![
        r(Adjective), r(Preposition), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_adj_of_det_nounpl_vsg", vec![
        r(Adjective), r(Preposition), r(Determiner), r(NounPl), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_adj_of_det_nounpl_be_adj", vec![
        r(Adjective), r(Preposition), r(Determiner), r(NounPl), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("oneof_adj_of_det_adj_nounpl_vpast", vec![
        r(Adjective), r(Preposition), r(Determiner), r(Adjective), r(NounPl), r(VerbPast),
    ], s);
}
