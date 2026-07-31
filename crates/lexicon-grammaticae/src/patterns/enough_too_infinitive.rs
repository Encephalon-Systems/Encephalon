// patterns/enough_too_infinitive.rs - Degree complements with a result infinitive:
// "ADJ enough to VERB" and "too ADJ to VERB".
// "He is old enough to drive", "She is too young to drink",
// "It is warm enough to swim", "He runs fast enough to win".
//
// Tagging notes: "enough" → Determiner (post-adjective degree), "too" → Adverb,
// "to" → Preposition + base verb. The matrix copula/verb keeps its own agreement.
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // "be ADJ enough to VERB"
    // "He is old enough to drive"
    // =========================================================
    lexicon.add_pattern_with_purpose("etoo_be_adj_enough_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Determiner), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_be_adj_enough_to_verb_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Determiner), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_npsubj_be_adj_enough_to_verb", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Determiner), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_be_adj_enough_to_be_pp", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Determiner), r(Preposition), r(VerbBe), r(VerbPast),
    ], s.clone());

    // =========================================================
    // "be too ADJ to VERB"
    // "She is too young to drink"
    // =========================================================
    lexicon.add_pattern_with_purpose("etoo_be_too_adj_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_be_too_adj_to_verb_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_npsubj_be_too_adj_to_verb", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_be_too_adj_to_verb_pron", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(VerbBase), r(PronounObj),
    ], s.clone());
    // "too ADJ for NP to VERB"
    lexicon.add_pattern_with_purpose("etoo_be_too_adj_for_pron_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // "VERB ADV enough to VERB"
    // "He runs fast enough to win"
    // =========================================================
    lexicon.add_pattern_with_purpose("etoo_vsg_adv_enough_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Determiner), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_vpl_adv_enough_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Determiner), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_vpast_adv_enough_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Determiner), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // "enough + NOUN + to VERB" (quantitative enough)
    // "I have enough money to buy it", "We have enough time to finish"
    // =========================================================
    lexicon.add_pattern_with_purpose("etoo_have_enough_noun_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_have_enough_noun_to_verb_obj", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Preposition), r(VerbBase), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("etoo_has_enough_noun_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());

    // "too ADJ" predicative on its own with result clause omitting object
    lexicon.add_pattern_with_purpose("etoo_be_too_adv_adj_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Preposition), r(VerbBase),
    ], s);
}
