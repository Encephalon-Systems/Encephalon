// patterns/coordinated_subjects.rs - two noun phrases joined by a conjunction
// acting as a single (plural) subject. Previously rejected ("the dog and the cat
// played" → no match):
//
//   "the dog and the cat played"
//   "the tall man and the short woman left"
//   "the man and the woman bought a house"
//
// All frames use past-tense verbs: a coordinated subject is semantically plural,
// but the noun immediately before the verb is singular, which would trip the
// nearest-noun agreement walk under present tense. VerbPast carries no number, so
// these stay valid. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Bare coordinated NPs, intransitive ───────────────────────────────────
    // "the dog and the cat played"
    lexicon.add_pattern_with_purpose("coord_det_nsg_conj_det_nsg_vpast", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the dogs and the cats played"
    lexicon.add_pattern_with_purpose("coord_det_npl_conj_det_npl_vpast", vec![
        r(Determiner), r(NounPl), r(Conjunction), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    // "the dog and the cats played" (mixed number)
    lexicon.add_pattern_with_purpose("coord_det_nsg_conj_det_npl_vpast", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());

    // ── Coordinated NPs with adjectives ──────────────────────────────────────
    // "the tall man and the short woman left"
    lexicon.add_pattern_with_purpose("coord_det_adj_nsg_conj_det_adj_nsg_vpast", vec![
        r(Determiner), r(Adjective), r(NounSg), r(Conjunction), r(Determiner), r(Adjective), r(NounSg), r(VerbPast),
    ], s.clone());
    // "the old men and the young boys cheered"
    lexicon.add_pattern_with_purpose("coord_det_adj_npl_conj_det_adj_npl_vpast", vec![
        r(Determiner), r(Adjective), r(NounPl), r(Conjunction), r(Determiner), r(Adjective), r(NounPl), r(VerbPast),
    ], s.clone());

    // ── Coordinated subject + trailing adverb ────────────────────────────────
    // "the dog and the cat played outside"
    lexicon.add_pattern_with_purpose("coord_det_nsg_conj_det_nsg_vpast_adv", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(Adverb),
    ], s.clone());

    // ── Coordinated subject + transitive verb + object ───────────────────────
    // "the man and the woman bought a house"
    lexicon.add_pattern_with_purpose("coord_det_nsg_conj_det_nsg_vpast_det_nsg", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "the boys and the girls shared the toys"
    lexicon.add_pattern_with_purpose("coord_det_npl_conj_det_npl_vpast_det_npl", vec![
        r(Determiner), r(NounPl), r(Conjunction), r(Determiner), r(NounPl), r(VerbPast), r(Determiner), r(NounPl),
    ], s.clone());
    // "the old man and the young boy built a fort"
    lexicon.add_pattern_with_purpose("coord_adj_subjects_vpast_det_nsg", vec![
        r(Determiner), r(Adjective), r(NounSg), r(Conjunction), r(Determiner), r(Adjective), r(NounSg),
        r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Coordinated subject + manner adverb + verb ───────────────────────────
    // "the cat and the dog quietly slept"
    lexicon.add_pattern_with_purpose("coord_det_nsg_conj_det_nsg_adv_vpast", vec![
        r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(Adverb), r(VerbPast),
    ], s);
}
