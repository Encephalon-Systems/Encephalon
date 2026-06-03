// patterns/aspectual_phase.rs - Phase / aspectual verbs with complements
// "She started to cry", "He stopped working", "They kept talking", "I began to read"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // PHASE VERB + TO-INFINITIVE
    // "She started to cry", "He began to understand"
    // =========================================================

    lexicon.add_pattern_with_purpose("phase_sg3_past_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("phase_subj_past_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("phase_sg3_pres_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // "She started to read a book" (with object)
    lexicon.add_pattern_with_purpose("phase_subj_past_to_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // PHASE VERB + GERUND
    // "He stopped working", "They kept talking", "She finished eating"
    // =========================================================

    lexicon.add_pattern_with_purpose("phase_sg3_past_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("phase_subj_past_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("phase_sg3_pres_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbIng),
    ], s.clone());

    // "They kept talking loudly" (gerund + adverb)
    lexicon.add_pattern_with_purpose("phase_subj_past_gerund_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Adverb),
    ], s.clone());

    // "She finished reading the book" (gerund + object)
    lexicon.add_pattern_with_purpose("phase_sg3_past_gerund_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // CONTINUE / KEEP ON
    // "He kept on running", "She went on speaking"
    // =========================================================

    lexicon.add_pattern_with_purpose("phase_sg3_past_adv_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbIng),
    ], s.clone());

    // =========================================================
    // PHASE VERB + NOUN OBJECT
    // "She started the project", "He finished the race"
    // =========================================================

    lexicon.add_pattern_with_purpose("phase_sg3_past_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("phase_subj_past_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // MODAL PHASE: "I will start working", "She should stop smoking"
    // =========================================================

    lexicon.add_pattern_with_purpose("phase_modal_subj_verb_gerund", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("phase_modal_sg3_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // INCHOATIVE BE + GETTING + ADJ
    // "It is getting dark", "She is getting better"
    // =========================================================

    lexicon.add_pattern_with_purpose("phase_sg3_be_getting_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Adjective),
    ], s);
}
