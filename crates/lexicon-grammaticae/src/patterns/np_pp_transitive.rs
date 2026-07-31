// patterns/np_pp_transitive.rs - prepositional-phrase modifiers around the core
// of a transitive clause: a PP postmodifying the subject, a PP postmodifying the
// object, and a clause-final PP adjunct. All previously rejected:
//
//   "the man in the coat read a book"          (subject postmodifier)
//   "she read the book on the table"           (object postmodifier)
//   "the dog ran across the field to the gate" (two stacked adjuncts)
//
// Past tense throughout so the matcher's nearest-noun agreement walk is never
// triggered by an intervening PP object. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── PP postmodifying the subject of a transitive clause ──────────────────
    // "the man in the coat read a book"
    lexicon.add_pattern_with_purpose("nptr_subjpp_det_nsg_prep_det_nsg_vpast_det_nsg", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
        r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "the men in the room moved the tables"
    lexicon.add_pattern_with_purpose("nptr_subjpp_det_npl_prep_det_nsg_vpast_det_npl", vec![
        r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg),
        r(VerbPast), r(Determiner), r(NounPl),
    ], s.clone());

    // ── PP postmodifying the object of a transitive clause ───────────────────
    // "she read the book on the table"
    lexicon.add_pattern_with_purpose("nptr_objpp_pron_vpast_det_nsg_prep_det_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "the girl found the keys under the chair"
    lexicon.add_pattern_with_purpose("nptr_objpp_det_nsg_vpast_det_npl_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounPl), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "he placed a cup on the shelf"
    lexicon.add_pattern_with_purpose("nptr_objpp_pron_vpast_det_nsg_prep_det_nsg2", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Two stacked clause-final PP adjuncts ─────────────────────────────────
    // "the dog ran across the field to the gate"
    lexicon.add_pattern_with_purpose("nptr_2pp_det_nsg_vpast_prep_det_nsg_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast),
        r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "she walked from the house into the garden"
    lexicon.add_pattern_with_purpose("nptr_2pp_pron_vpast_prep_det_nsg_prep_det_nsg", vec![
        r(PronounSubj), r(VerbPast),
        r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "the children played in the park until the evening"
    lexicon.add_pattern_with_purpose("nptr_2pp_det_npl_vpast_prep_det_nsg_prep_det_nsg", vec![
        r(Determiner), r(NounPl), r(VerbPast),
        r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Transitive verb + object + PP adjunct ────────────────────────────────
    // "the man read a book in the library"
    lexicon.add_pattern_with_purpose("nptr_vobjpp_det_nsg_vpast_det_nsg_prep_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg),
        r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "they ate the meal with a fork"
    lexicon.add_pattern_with_purpose("nptr_vobjpp_pron_vpast_det_nsg_prep_det_nsg", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // ── Subject PP + intransitive + final PP adjunct ─────────────────────────
    // "the cat in the house slept on a cushion"
    lexicon.add_pattern_with_purpose("nptr_subjpp_intr_finalpp", vec![
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
        r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
