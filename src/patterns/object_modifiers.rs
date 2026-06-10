// patterns/object_modifiers.rs - richer object noun phrases in a transitive
// clause: stacked attributive adjectives on the object, and an object followed
// by a prepositional-phrase adjunct. Previously rejected:
//
//   "the man read a long boring book"          (object with two adjectives)
//   "he bought a big red car in the city"      (stacked-adj object + PP adjunct)
//   "the men moved the big heavy boxes"
//
// Past tense throughout, so subject-verb agreement is unconstrained. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Object with two stacked adjectives ───────────────────────────────────
    // "the man read a long boring book"
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_det_adj_adj_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());
    // "she read a long boring book"
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_det_adj_adj_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());
    // "the men moved the big heavy boxes"
    lexicon.add_pattern_with_purpose("objmod_det_npl_vpast_det_adj_adj_npl", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounPl),
    ], s.clone());
    // "they bought the big red cars"
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_det_adj_adj_npl", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounPl),
    ], s.clone());

    // ── Object with three stacked adjectives ─────────────────────────────────
    // "the man read a long boring old book"
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_det_adj_adj_adj_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());

    // ── Stacked-adj object + PP adjunct ──────────────────────────────────────
    // "he bought a big red car in the city"
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_det_adj_adj_nsg_prep_det_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "the woman bought a big red car in the city"
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_det_adj_adj_nsg_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Intensified-adjective object ─────────────────────────────────────────
    // "the man read a very long book"
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_det_adv_adj_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adverb), r(Adjective), r(NounSg),
    ], s.clone());
    // "she wrote a very long letter"
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_det_adv_adj_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adverb), r(Adjective), r(NounSg),
    ], s);
}
