// patterns/multiplicative_comparison.rs - multiplied equative comparisons.
// "It is twice as big as the old one", "He is three times as strong",
// "This room is half as large as that one".
//
// Tagging notes: "twice"/"half" → Adverb, "three times" → Number + NounPl;
// the equative "as ADJ as" is Adverb Adjective Conjunction; the standard is an NP.
// All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "It is twice as big as the old one"
    lexicon.add_pattern_with_purpose("mult_be_adv_as_adj_as_det_adj_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_adv_as_adj_as_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_adv_as_adj_as_pronobj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_adv_as_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective),
    ], s.clone());

    // "He is three times as strong" (Number NounPl as Adjective)
    lexicon.add_pattern_with_purpose("mult_be_num_times_as_adj", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(NounPl), r(Adverb), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_num_times_as_adj_as_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(NounPl), r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_num_times_as_adj_as_pronobj", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(NounPl), r(Adverb), r(Adjective), r(Conjunction), r(PronounObj),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("mult_detnoun_be_adv_as_adj_as_det_noun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_detnoun_be_num_times_as_adj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Number), r(NounPl), r(Adverb), r(Adjective),
    ], s.clone());

    // verbal: "He earns twice as much as her"
    lexicon.add_pattern_with_purpose("mult_vsg_adv_as_adj_as_pronobj", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_vsg_num_times_as_adv", vec![
        r(PronounSubj), r(VerbSg), r(Number), r(NounPl), r(Adverb), r(Adverb),
    ], s.clone());

    // "twice the size" measure NP
    lexicon.add_pattern_with_purpose("mult_be_adv_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_num_times_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(NounPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_adv_as_adv", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("mult_be_adv_as_adj_as_det_adj_noun_pl", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(NounPl),
    ], s);
}
