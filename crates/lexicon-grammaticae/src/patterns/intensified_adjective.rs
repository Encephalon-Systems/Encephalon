// patterns/intensified_adjective.rs - an attributive adjective premodified by a
// degree adverb ("very", "quite", "rather", "extremely") inside the subject NP.
// Previously rejected ("the very old man slept" → no match):
//
//   "the very old man slept"
//   "a quite tall woman smiled"
//   "the extremely large dog barked"
//
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Intransitive past ────────────────────────────────────────────────────
    // "the very old man slept"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_nsg_vpast", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the very old men slept"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_npl_vpast", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());
    // "very old men slept" (bare plural)
    lexicon.add_pattern_with_purpose("intadj_adv_adj_npl_vpast", vec![
        r(Adverb), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());

    // ── Intensified, stacked with a second adjective ─────────────────────────
    // "the very big red ball rolled"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_adj_nsg_vpast", vec![
        r(Determiner), r(Adverb), r(Adjective), r(Adjective), r(NounSg), r(VerbPast),
    ], s.clone());

    // ── Copular ──────────────────────────────────────────────────────────────
    // "the very old man is wise"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_nsg_vbe_adj", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    // "the very tall trees are green"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_npl_vbe_adj", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounPl), r(VerbBe), r(Adjective),
    ], s.clone());

    // ── Present tense (head/verb agree) ──────────────────────────────────────
    // "the very old man sleeps"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_nsg_vsg", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounSg), r(VerbSg),
    ], s.clone());
    // "the very old men sleep"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_npl_vpl", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounPl), r(VerbPl),
    ], s.clone());

    // ── Transitive ───────────────────────────────────────────────────────────
    // "the very big dog chased a cat"
    lexicon.add_pattern_with_purpose("intadj_det_adv_adj_nsg_vpast_det_nsg", vec![
        r(Determiner), r(Adverb), r(Adjective), r(NounSg), r(VerbPast), r(Determiner), r(NounSg),
    ], s);
}
