// patterns/np_pp_postmodifier.rs - subject noun phrases postmodified by a
// prepositional phrase, then an intransitive verb. These are extremely common
// yet were previously rejected ("the cat in the house slept" → no match):
//
//   "the cat in the house slept"
//   "the old man in the room smiled"
//   "the birds on the wire sang"
//
// Past tense is used for the bulk because VerbPast agrees with any subject, so
// the postmodifier's object noun can never trip the nearest-noun agreement walk.
// The handful of present-tense frames keep the head noun, the PP object, and the
// verb all in the same number so agreement still holds. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Past tense (agreement-safe across all number combinations) ───────────
    // "the cat in the house slept"
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_nsg_vpast", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the cat near the trees slept"
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_npl_vpast", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    // "the cats in the house slept"
    lexicon.add_pattern_with_purpose("nppp_det_npl_prep_det_nsg_vpast", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the dogs in the gardens slept"
    lexicon.add_pattern_with_purpose("nppp_det_npl_prep_det_npl_vpast", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    // "the old man in the room smiled" (adjective in the head NP)
    lexicon.add_pattern_with_purpose("nppp_det_adj_nsg_prep_det_nsg_vpast", vec![
        r(Determiner), r(Adjective), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the young birds on the wire sang"
    lexicon.add_pattern_with_purpose("nppp_det_adj_npl_prep_det_nsg_vpast", vec![
        r(Determiner), r(Adjective), r(NounPl), r(Preposition), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "a man in pain groaned" (PP object is a bare noun, no determiner)
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_nsg_vpast", vec![
        r(Determiner), r(NounSg), r(Preposition), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the cat on the warm mat slept" (adjective inside the PP object)
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_adj_nsg_vpast", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(Adjective), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the cat in the house slept soundly" (trailing manner adverb)
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_nsg_vpast_adv", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Adverb),
    ], s.clone());
    // "the children near the river laughed loudly"
    lexicon.add_pattern_with_purpose("nppp_det_npl_prep_det_nsg_vpast_adv", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Adverb),
    ], s.clone());
    // "a bird on a branch sang sweetly"
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_nsg_vpast_adv2", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Adverb),
    ], s.clone());

    // ── Present tense (number kept consistent so agreement holds) ────────────
    // "the cat in the house sleeps" (all singular)
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_nsg_vsg", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    // "the cats in the trees sleep" (all plural)
    lexicon.add_pattern_with_purpose("nppp_det_npl_prep_det_npl_vpl", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounPl), r(VerbPl),
    ], s.clone());
    // "the old man in the house sleeps" → "the old man in the room rests"
    lexicon.add_pattern_with_purpose("nppp_det_adj_nsg_prep_det_nsg_vsg", vec![
        r(Determiner), r(Adjective), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());

    // ── Copular: NP + PP + be + adjective/noun ───────────────────────────────
    // "the man in the corner was tired"
    lexicon.add_pattern_with_purpose("nppp_det_nsg_prep_det_nsg_vbe_adj", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    // "the books on the shelf were old"
    lexicon.add_pattern_with_purpose("nppp_det_npl_prep_det_nsg_vbe_adj", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s);
}
