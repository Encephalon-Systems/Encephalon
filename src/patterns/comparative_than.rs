// patterns/comparative_than.rs - Comparative clauses with a "than" complement.
// "He is bigger than me", "She is more careful than the teacher",
// "He runs faster than us", "It is bigger than I thought",
// "She is taller than I am".
// "than" tags as a (simple) preposition; comparative adjectives/adverbs and the
// periphrastic "more + adjective" are both covered. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // BE + COMPARATIVE ADJECTIVE + THAN + ...
    // "He is bigger than me", "She is taller than the boy"
    // =========================================================

    lexicon.add_pattern_with_purpose("cmpthan_be_adj_than_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_adj_than_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // bare subject-pronoun complement (formal, with the verb elided):
    // "He is taller than she", "She is older than he"
    lexicon.add_pattern_with_purpose("cmpthan_be_adj_than_subj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(PronounSubj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_adj_than_subj_be", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(PronounSubj), r(VerbBe),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_adj_than_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // noun-phrase subject: "This car is faster than that car"
    lexicon.add_pattern_with_purpose("cmpthan_det_noun_be_adj_than_det_noun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // PERIPHRASTIC "MORE + ADJECTIVE" — "more" resolves to an Adverb (degree),
    // so the comparative phrase is Adverb + Adjective.
    // "She is more careful than me", "She is more careful than I am"
    // =========================================================

    lexicon.add_pattern_with_purpose("cmpthan_be_adv_adj_than_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_adv_adj_than_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_adv_adj_than_subj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(PronounSubj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_adv_adj_than_subj_be", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective),
        r(Preposition), r(PronounSubj), r(VerbBe),
    ], s.clone());

    // legacy "more"-as-Adjective frames (kept for resolver variance)
    lexicon.add_pattern_with_purpose("cmpthan_be_more_adj_than_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adjective), r(Preposition), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_more_adj_than_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adjective),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_be_more_adj_than_subj_be", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adjective),
        r(Preposition), r(PronounSubj), r(VerbBe),
    ], s.clone());

    // =========================================================
    // COMPARATIVE ADVERB WITH A LEXICAL VERB
    // "He runs faster than me", "They work harder than us"
    // =========================================================

    lexicon.add_pattern_with_purpose("cmpthan_vsg_adv_than_obj", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_vpl_adv_than_obj", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Preposition), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_vsg_adv_than_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(PronounSubj), r(VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_vpast_adv_than_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // comparative object after a transitive verb: "I have more books than you"
    lexicon.add_pattern_with_purpose("cmpthan_vpl_adj_noun_pl_than_obj", vec![
        r(PronounSubj), r(VerbPl), r(Adjective), r(NounPl), r(Preposition), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cmpthan_vsg_adj_noun_pl_than_obj", vec![
        r(PronounSubj), r(VerbSg), r(Adjective), r(NounPl), r(Preposition), r(PronounObj),
    ], s.clone());

    // "less + adjective" comparative
    lexicon.add_pattern_with_purpose("cmpthan_be_less_adj_than_obj", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(Adjective), r(Preposition), r(PronounObj),
    ], s.clone());

    // comparative + than + numeral noun phrase: "It is bigger than ten meters"
    lexicon.add_pattern_with_purpose("cmpthan_be_adj_than_num_noun_pl", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(Number), r(NounPl),
    ], s);
}
