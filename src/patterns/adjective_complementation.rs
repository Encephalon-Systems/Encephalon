// patterns/adjective_complementation.rs - Predicative adjectives with complements
// "I am glad to help", "She is afraid of dogs", "We are interested in art"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // BE + ADJECTIVE + TO-INFINITIVE
    // "I am glad to help", "She is happy to see you"
    // =========================================================

    lexicon.add_pattern_with_purpose("adjc_subj_be_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_sg3_be_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // "I am glad to see you" (to + verb + object)
    lexicon.add_pattern_with_purpose("adjc_subj_be_adj_to_verb_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // BE + ADJECTIVE + PREP + NOUN
    // "She is afraid of dogs", "We are interested in art"
    // =========================================================

    lexicon.add_pattern_with_purpose("adjc_sg3_be_adj_prep_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_subj_be_adj_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_sg3_be_adj_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_subj_be_adj_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // BE + ADJECTIVE + PREP + GERUND
    // "I am good at swimming", "She is tired of waiting"
    // =========================================================

    lexicon.add_pattern_with_purpose("adjc_subj_be_adj_prep_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_sg3_be_adj_prep_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbIng),
    ], s.clone());

    // =========================================================
    // BE + ADJECTIVE + THAT-CLAUSE
    // "I am sure that he will come", "She is glad that it ended"
    // =========================================================

    lexicon.add_pattern_with_purpose("adjc_subj_be_adj_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_sg3_be_adj_that_modal_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary),
        r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // NOUN-PHRASE SUBJECT + BE + ADJECTIVE + COMPLEMENT
    // "The students are ready to begin"
    // =========================================================

    lexicon.add_pattern_with_purpose("adjc_det_noun_pl_be_adj_to_verb", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adjc_det_noun_be_adj_prep_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // COMPARATIVE ADJECTIVE COMPLEMENT
    // "I am happier than before" handled in comparatives; here:
    // "She is ready for the test"
    // =========================================================

    lexicon.add_pattern_with_purpose("adjc_sg3_be_adj_prep_det_noun2", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s);
}
