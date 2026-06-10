// patterns/np_modifier_extras.rs - the remaining productive noun-phrase modifier
// frames surfaced by probing: stacked adjectives in existentials, object PP
// postmodifiers under a full noun subject, verb + adverb + PP adjuncts, partitive
// heads with an adjective, numeral-quantified subjects, and nested PP
// postmodifiers. All previously rejected:
//
//   "there was a big red ball"
//   "the man saw the bird on the roof"
//   "the dog ran quickly across the field"
//   "a group of small children played"
//   "two small dogs chased the ball"
//   "the house at the end of the road burned"
//
// Past tense for agreement-bearing frames. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Existential with stacked adjectives ("there" is tagged Adverb) ───────
    // "there was a big red ball"
    lexicon.add_pattern_with_purpose("nmx_there_vbe_det_adj_adj_nsg", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());
    // "there were big red balls"
    lexicon.add_pattern_with_purpose("nmx_there_vpl_adj_adj_npl", vec![
        r(Adverb), r(VerbPl), r(Adjective), r(Adjective), r(NounPl),
    ], s.clone());
    // "there was a very old man"
    lexicon.add_pattern_with_purpose("nmx_there_vbe_det_adv_adj_nsg", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(Adverb), r(Adjective), r(NounSg),
    ], s.clone());

    // ── Noun subject + transitive + object PP postmodifier ───────────────────
    // "the man saw the bird on the roof"
    lexicon.add_pattern_with_purpose("nmx_det_nsg_vpast_det_nsg_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "the men saw the birds on the roof"
    lexicon.add_pattern_with_purpose("nmx_det_npl_vpast_det_npl_prep_det_nsg", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Subject + verb + adverb + PP adjunct ─────────────────────────────────
    // "the dog ran quickly across the field"
    lexicon.add_pattern_with_purpose("nmx_det_nsg_vpast_adv_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "she ran quickly to the door"
    lexicon.add_pattern_with_purpose("nmx_pron_vpast_adv_prep_det_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "the children played happily in the park"
    lexicon.add_pattern_with_purpose("nmx_det_npl_vpast_adv_prep_det_nsg", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Adverb), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Partitive head + adjective in the of-phrase ──────────────────────────
    // "a group of small children played"
    lexicon.add_pattern_with_purpose("nmx_det_nsg_prep_adj_npl_vpast", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());
    // "a pile of old books fell"
    lexicon.add_pattern_with_purpose("nmx_det_nsg_prep_adj_npl_vpast2", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());
    // "a group of small children played in the garden"
    lexicon.add_pattern_with_purpose("nmx_det_nsg_prep_adj_npl_vpast_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Adjective), r(NounPl), r(VerbPast),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Numeral-quantified subjects ──────────────────────────────────────────
    // "two dogs barked"
    lexicon.add_pattern_with_purpose("nmx_num_npl_vpast", vec![
        r(Number), r(NounPl), r(VerbPast),
    ], s.clone());
    // "two small dogs barked"
    lexicon.add_pattern_with_purpose("nmx_num_adj_npl_vpast", vec![
        r(Number), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());
    // "two dogs chased the cat"
    lexicon.add_pattern_with_purpose("nmx_num_npl_vpast_det_nsg", vec![
        r(Number), r(NounPl), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "two small dogs chased the ball"
    lexicon.add_pattern_with_purpose("nmx_num_adj_npl_vpast_det_nsg", vec![
        r(Number), r(Adjective), r(NounPl), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "two dogs ran across the field"
    lexicon.add_pattern_with_purpose("nmx_num_npl_vpast_prep_det_nsg", vec![
        r(Number), r(NounPl), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "two dogs play" (present, plural agreement)
    lexicon.add_pattern_with_purpose("nmx_num_npl_vpl", vec![
        r(Number), r(NounPl), r(VerbPl),
    ], s.clone());
    // "two small dogs are loud" (present copular)
    lexicon.add_pattern_with_purpose("nmx_num_adj_npl_vpl_adj", vec![
        r(Number), r(Adjective), r(NounPl), r(VerbPl), r(Adjective),
    ], s.clone());

    // ── Nested PP postmodifier on the subject ────────────────────────────────
    // "the house at the end of the road burned"
    lexicon.add_pattern_with_purpose("nmx_det_nsg_prep_det_nsg_prep_det_nsg_vpast", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the books at the back of the shelf fell"
    lexicon.add_pattern_with_purpose("nmx_det_npl_prep_det_nsg_prep_det_nsg_vpast", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the man at the front of the room spoke" → nested PP + intransitive (present sg)
    lexicon.add_pattern_with_purpose("nmx_det_nsg_prep_det_nsg_prep_det_nsg_vsg", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());

    // ── Noun subject + transitive + stacked-adj object (noun subject form) ───
    // "the woman read a long boring book"  (complements the pronoun-subject form)
    lexicon.add_pattern_with_purpose("nmx_det_nsg_vpast_det_adj_adj_nsg_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
