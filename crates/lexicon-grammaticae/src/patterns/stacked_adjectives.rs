// patterns/stacked_adjectives.rs - noun phrases with two or three stacked
// attributive adjectives. Single-adjective NPs were covered, but "the big red
// ball rolled" was rejected. Adjective stacking is fully productive in English:
//
//   "the big red ball rolled"
//   "the old wooden door creaked"
//   "a small black plastic box fell"
//
// Past tense for the bulk (agreement-free); present-tense variants keep the head
// noun and verb in the same number. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Two adjectives, intransitive past ────────────────────────────────────
    // "the big red ball rolled"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_nsg_vpast", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the big red balls rolled"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_npl_vpast", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());
    // "big red balls rolled" (bare plural, no determiner)
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpast", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());

    // ── Bare-plural stacked-adjective subjects (also catch numeral-as-adjective
    //    homographs, e.g. "two small dogs" where "two" resolves to Adjective) ──
    // "fierce wild dogs chased the cat"
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpast_det_nsg", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "fierce wild dogs chased the cats"
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpast_det_npl", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPast), r(Determiner), r(NounPl),
    ], s.clone());
    // "small fierce dogs are loud"
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpl_adj", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPl), r(Adjective),
    ], s.clone());
    // "big red balls rolled away"
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpast_adv", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPast), r(Adverb),
    ], s.clone());
    // "big red balls roll" (present plural)
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpl", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPl),
    ], s.clone());
    // "fierce wild dogs ran across the field"
    lexicon.add_pattern_with_purpose("stkadj_adj_adj_npl_vpast_prep_det_nsg", vec![
        r(Adjective), r(Adjective), r(NounPl), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Three adjectives, intransitive past ──────────────────────────────────
    // "the big red rubber ball bounced"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_adj_nsg_vpast", vec![
        r(Determiner), r(Adjective), r(Adjective), r(Adjective), r(NounSg), r(VerbPast),
    ], s.clone());
    // "a small black plastic box fell"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_adj_npl_vpast", vec![
        r(Determiner), r(Adjective), r(Adjective), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());

    // ── Two adjectives + trailing adverb ─────────────────────────────────────
    // "the big red ball rolled away"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_nsg_vpast_adv", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounSg), r(VerbPast), r(Adverb),
    ], s.clone());

    // ── Transitive: stacked-adj subject + verb + object ──────────────────────
    // "the big black dog chased a cat"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_nsg_vpast_det_nsg", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounSg), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "the big black dogs chased the cats"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_npl_vpast_det_npl", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounPl), r(VerbPast), r(Determiner), r(NounPl),
    ], s.clone());

    // ── Copular: stacked-adj subject + be + adjective ────────────────────────
    // "the big red ball is round"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_nsg_vbe_adj", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    // "the small grey kittens are soft"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_npl_vbe_adj", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounPl), r(VerbBe), r(Adjective),
    ], s.clone());

    // ── Present tense (head noun and verb agree) ─────────────────────────────
    // "the big red ball rolls"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_nsg_vsg", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounSg), r(VerbSg),
    ], s.clone());
    // "the big red balls roll"
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_npl_vpl", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounPl), r(VerbPl),
    ], s.clone());
    // "the old wooden table is in the hall" → present copular + PP
    lexicon.add_pattern_with_purpose("stkadj_det_adj_adj_nsg_vbe_prep_det_nsg", vec![
        r(Determiner), r(Adjective), r(Adjective), r(NounSg), r(VerbBe), r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
