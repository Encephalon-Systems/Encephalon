// patterns/stative_mental.rs - Stative, cognition, and perception predicates
// "I know the answer", "She loves music", "We understand the problem"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + COGNITION VERB + DET + NOUN
    // "I know the answer", "She remembers the day"
    // =========================================================

    lexicon.add_pattern_with_purpose("mental_subj_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("mental_sg3_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // Bare mass/plural object: "She loves music", "We like animals"
    lexicon.add_pattern_with_purpose("mental_subj_verb_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("mental_sg3_verb_noun_sg", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // COGNITION VERB + THAT-CLAUSE
    // "I know that he is right", "She thinks that it works"
    // =========================================================

    lexicon.add_pattern_with_purpose("mental_subj_verb_that_subj_be_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("mental_sg3_verb_that_subj_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbSg),
    ], s.clone());

    // "I think that they will come" (that + modal clause)
    lexicon.add_pattern_with_purpose("mental_subj_verb_that_subj_modal_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // COGNITION VERB + EMBEDDED QUESTION
    // "I know what you mean", "She forgot where it was"
    // =========================================================

    lexicon.add_pattern_with_purpose("mental_subj_verb_qword_subj_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("mental_sg3_verb_qword_subj_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // PERCEPTION + ADJECTIVE/ADVERB (linking)
    // "It looks good", "That sounds great", "This tastes wonderful"
    // =========================================================

    lexicon.add_pattern_with_purpose("perc_sg3_verb_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_det_noun_verb_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Adjective),
    ], s.clone());

    // "It looks like rain" (perception + like + noun)
    lexicon.add_pattern_with_purpose("perc_sg3_verb_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::NounSg),
    ], s.clone());

    // "It smells like fresh bread" (like + adj + noun)
    lexicon.add_pattern_with_purpose("perc_sg3_verb_prep_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // EMOTION VERB + TO-INFINITIVE
    // "I love to read", "She hates to wait"
    // =========================================================

    lexicon.add_pattern_with_purpose("mental_subj_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("mental_sg3_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // EMOTION VERB + GERUND
    // "I enjoy reading", "She likes swimming"
    // =========================================================

    lexicon.add_pattern_with_purpose("mental_subj_verb_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("mental_sg3_verb_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbIng),
    ], s.clone());

    // "I enjoy reading books" (gerund + object)
    lexicon.add_pattern_with_purpose("mental_subj_verb_gerund_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // POSSESSIVE-LIKE STATIVE: "I have a question", "She owns a car"
    // =========================================================

    lexicon.add_pattern_with_purpose("mental_subj_have_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::NounSg),
    ], s);
}
