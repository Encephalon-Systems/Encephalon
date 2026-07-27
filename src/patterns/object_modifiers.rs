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
    ], s.clone());

    // ── BARE (determiner-less) objects with two premodifiers ─────────────────
    // Everything above assumes the object NP has a determiner. A bare one with
    // TWO premodifiers matched nothing, so "they saw very big dogs" and "they
    // saw big red dogs" were rejected while "they saw big dogs" (one modifier)
    // and "they saw the very big dogs" (determined) both passed — and the same
    // shapes in SUBJECT position were fine all along, via stacked_adjectives.rs.
    // Mapped with examples/probe_bare_np.rs, which prints the bare-vs-determined
    // grid these patterns fill in.
    //
    // Attributive participles reach these too, since rule 1f retags them to
    // Adjective ("they saw carefully written books").

    // Adverb + adjective: "they saw very big dogs", "they ate very fresh bread"
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_adv_adj_npl", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Adjective), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_adv_adj_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_adv_adj_npl", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(Adjective), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_adv_adj_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_det_npl_vpast_adv_adj_npl", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Adverb), r(Adjective), r(NounPl),
    ], s.clone());

    // Determined object with adverb + adjective, PLURAL head. The singular
    // counterpart (..._det_adv_adj_nsg) existed; the plural did not, so "they
    // saw the carefully written books" had no frame.
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_det_adv_adj_npl", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adverb), r(Adjective), r(NounPl),
    ], s.clone());

    // Two stacked adjectives: "they saw big red dogs"
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_adj_adj_npl", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(Adjective), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_pron_vpast_adj_adj_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_adj_adj_npl", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adjective), r(Adjective), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_det_nsg_vpast_adj_adj_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objmod_det_npl_vpast_adj_adj_npl", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Adjective), r(Adjective), r(NounPl),
    ], s);
}
