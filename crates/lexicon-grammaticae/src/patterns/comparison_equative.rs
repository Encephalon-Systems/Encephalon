// patterns/comparison_equative.rs - Equative and "the same as" comparisons
// "She is as tall as her brother", "It costs the same as before", "He runs as fast as me"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // AS + ADJ + AS + NOUN/PRONOUN
    // "She is as tall as her brother", "He is as strong as me"
    // (as = Adverb / Conjunction handled lexically; first as = Adverb)
    // =========================================================

    lexicon.add_pattern_with_purpose("equ_sg3_be_as_adj_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("equ_subj_be_as_adj_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    // "She is as tall as her brother" (as + adj + as + det + noun)
    lexicon.add_pattern_with_purpose("equ_sg3_be_as_adj_as_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // Same, but the possessor pronoun tags as object case before the noun
    // ("as her brother" → as + PronounObj + NounSg).
    lexicon.add_pattern_with_purpose("equ_sg3_be_as_adj_as_pron_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounObj),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // AS + ADVERB + AS (manner)
    // "He runs as fast as me", "She works as hard as him"
    // =========================================================

    lexicon.add_pattern_with_purpose("equ_sg3_verb_as_adv_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    // "He runs as fast as me" — "fast"/"hard" tag as Adjective in this lexicon.
    lexicon.add_pattern_with_purpose("equ_sg3_verb_as_adj_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("equ_subj_verb_as_adj_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("equ_subj_verb_as_adv_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // NOT AS ... AS (negative equative)
    // "It is not as cold as yesterday"
    // =========================================================

    lexicon.add_pattern_with_purpose("equ_sg3_be_not_as_adj_as_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // THE SAME (NOUN) AS
    // "It costs the same as before", "She has the same coat as me"
    // =========================================================

    lexicon.add_pattern_with_purpose("equ_sg3_verb_det_noun_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    // "It costs the same as before" — "same" tags Adjective, "before" Preposition.
    lexicon.add_pattern_with_purpose("equ_sg3_verb_det_adj_as_prep", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Preposition),
    ], s.clone());

    lexicon.add_pattern_with_purpose("equ_sg3_verb_det_adj_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("equ_subj_verb_det_noun_as_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // DIFFERENT FROM / SIMILAR TO
    // "This is different from that", "It is similar to the original"
    // =========================================================

    lexicon.add_pattern_with_purpose("equ_sg3_be_adj_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("equ_det_noun_be_adj_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // TWICE/HALF AS ... AS (multiplier equative)
    // "It is twice as big as mine"
    // =========================================================

    lexicon.add_pattern_with_purpose("equ_sg3_be_adv_as_adj_as_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::PronounObj),
    ], s);
}
