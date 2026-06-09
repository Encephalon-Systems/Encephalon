// patterns/degree_result.rs - Degree (so/such/too/enough) and result clauses
// "It was so cold", "She is such a kind person", "It is too hot to sleep"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SO + ADJECTIVE
    // "It was so cold", "She is so kind"
    // (so = Adverb modifying the adjective)
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_sg3_be_so_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("degree_subj_be_so_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective),
    ], s.clone());

    // "It was so cold that we left" (so + adj + result clause)
    lexicon.add_pattern_with_purpose("degree_sg3_be_so_adj_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // SUCH + (A) + (ADJ) + NOUN
    // "She is such a kind person", "They were such good friends"
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_sg3_be_such_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("degree_subj_be_such_adj_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // TOO + ADJECTIVE (+ TO-INFINITIVE)
    // "It is too hot", "It is too hot to sleep"
    // (too = Adverb)
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_sg3_be_too_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("degree_sg3_be_too_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("degree_subj_be_too_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // "I am too tired to work" (subject pronoun)
    lexicon.add_pattern_with_purpose("degree_subj_be_too_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // ADJECTIVE + ENOUGH (+ TO-INFINITIVE)
    // "She is old enough", "He is tall enough to reach it"
    // (enough = Adverb following the adjective)
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_sg3_be_adj_enough", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("degree_sg3_be_adj_enough_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Adverb), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // SO + ADVERB (manner)
    // "She ran so quickly", "He spoke so softly"
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_sg3_verbpast_so_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("degree_subj_verbpast_so_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // SO MANY/MUCH + NOUN
    // "There were so many people" handled by existential; here transitive:
    // "She has so many books"
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_sg3_have_so_quant_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // RESULT: "so ... that" with verb predicate
    // "He worked so hard that he succeeded"
    // =========================================================

    lexicon.add_pattern_with_purpose("degree_subj_verbpast_so_adv_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::VerbPast),
    ], s);
}
