// patterns/it_extraposition.rs - Extraposed "it" subjects and related constructions
// "It is important to study", "It seems that he left", "It takes time to learn"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // IT + BE + ADJ + TO-INFINITIVE
    // "It is important to study", "It was hard to believe"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_be_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // "It is important to study hard" (with adverb)
    lexicon.add_pattern_with_purpose("itextra_be_adj_to_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Adverb),
    ], s.clone());

    // "It is easy to learn a language" (with object)
    lexicon.add_pattern_with_purpose("itextra_be_adj_to_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // IT + BE + ADJ + THAT-CLAUSE
    // "It is clear that he lied", "It was obvious that she knew"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_be_adj_that_subj_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("itextra_be_adj_that_subj_verbpl", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // IT + BE + NOUN + TO-INFINITIVE
    // "It is a pleasure to meet you", "It was a mistake to go"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_be_det_noun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("itextra_be_det_noun_to_verb_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // IT + SEEM/APPEAR + THAT-CLAUSE
    // "It seems that he left", "It appears that they agree"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_seem_that_subj_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("itextra_seem_that_subj_verbpl", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // IT + TAKES + (TIME) + TO-INFINITIVE
    // "It takes time to learn", "It took years to finish"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_takes_noun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("itextra_took_noun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounPl),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // "It takes two people to do this" (number + noun)
    lexicon.add_pattern_with_purpose("itextra_takes_num_noun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Number),
        r(WordType::NounPl), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // IT + BE + ADJ + OF + OBJECT + TO-INFINITIVE
    // "It was kind of you to help"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_be_adj_of_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // IT + BE + ADJ + FOR + OBJECT + TO-INFINITIVE
    // "It is hard for me to understand"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_be_adj_for_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // IT + MODAL + BE + ADJ + TO-INFINITIVE
    // "It would be nice to relax"
    // =========================================================

    lexicon.add_pattern_with_purpose("itextra_modal_be_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl),
    ], s);
}
