// patterns/compound_predicates.rs - Coordinated verb phrases and predicate sharing
// "She sang and danced", "He opened the door and left", "We laughed and cried"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + VERB + AND + VERB
    // "She sang and danced", "They laughed and cried"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_sg3_verbpast_and_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cpred_subj_verbpast_and_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cpred_sg3_verb_and_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::VerbSg),
    ], s.clone());

    // =========================================================
    // SUBJECT + VERB + OBJECT + AND + VERB + OBJECT
    // "He opened the door and turned the light"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_subj_verbpast_det_noun_and_verbpast_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // "She opened the door and left" (transitive + intransitive)
    lexicon.add_pattern_with_purpose("cpred_sg3_verbpast_det_noun_and_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // SUBJECT + VERB + AND + VERB + OBJECT
    // "She turned and faced the crowd"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_sg3_verbpast_and_verbpast_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // COORDINATED ADJECTIVES (predicate)
    // "She is kind and generous", "It was cold and wet"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_sg3_be_adj_and_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cpred_subj_be_adj_and_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // COORDINATED MODALS/INFINITIVES
    // "I want to rest and relax", "She likes to read and write"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_subj_verb_to_verb_and_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // COORDINATED OBJECTS
    // "I bought apples and oranges", "She invited Tom and Jerry"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_subj_verbpast_noun_and_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounPl),
        r(WordType::Conjunction), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // CORRELATIVE BOTH ... AND (subject)
    // "Both the cat and the dog slept"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_both_det_noun_and_det_noun_verbpast", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // THREE-VERB SERIES: "I came, saw, and won"
    // =========================================================

    lexicon.add_pattern_with_purpose("cpred_subj_verbpast_verbpast_and_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::Conjunction), r(WordType::VerbPast),
    ], s);
}
