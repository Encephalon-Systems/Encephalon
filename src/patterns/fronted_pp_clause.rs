// patterns/fronted_pp_clause.rs - a prepositional phrase fronted as a sentence-
// initial adverbial, followed by the main clause. Very common, previously
// rejected ("in the morning the birds sang" → no match):
//
//   "in the morning the birds sang"
//   "during the film she slept"
//   "at dawn the rooster crowed"
//
// The fronted PP is the adjunct; the subject head sits right before the verb, so
// present-tense frames keep that head and the verb in agreement. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ── Fronted PP + noun-subject clause (past) ──────────────────────────────
    // "in the morning the birds sang"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_det_npl_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    // "in the house the man slept"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_det_nsg_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "in the gardens the children played"
    lexicon.add_pattern_with_purpose("frpp_prep_det_npl_det_npl_vpast", vec![
        r(Preposition), r(Determiner), r(NounPl), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    // "at dawn the rooster crowed" (PP object is a bare noun)
    lexicon.add_pattern_with_purpose("frpp_prep_nsg_det_nsg_vpast", vec![
        r(Preposition), r(NounSg), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // "at night the owls hunted"
    lexicon.add_pattern_with_purpose("frpp_prep_nsg_det_npl_vpast", vec![
        r(Preposition), r(NounSg), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());

    // ── Fronted PP + pronoun-subject clause (past) ───────────────────────────
    // "during the film she slept"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_pron_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    // "after the meal they rested" (PP-object plural)
    lexicon.add_pattern_with_purpose("frpp_prep_det_npl_pron_vpast", vec![
        r(Preposition), r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // ── Fronted PP + transitive clause (past) ────────────────────────────────
    // "in the room the man read a book"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_det_nsg_vpast_det_nsg", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // "during the trip she took many photos"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_pron_vpast_det_npl", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounPl),
    ], s.clone());

    // ── Fronted PP + present-tense clause (head/verb agree) ──────────────────
    // "in the house the man sleeps"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_det_nsg_vsg", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    // "in the trees the birds sing"
    lexicon.add_pattern_with_purpose("frpp_prep_det_nsg_det_npl_vpl", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounPl), r(VerbPl),
    ], s.clone());

    // ── Fronted PP with an adjective in the object NP ────────────────────────
    // "in the early morning the man woke"
    lexicon.add_pattern_with_purpose("frpp_prep_det_adj_nsg_det_nsg_vpast", vec![
        r(Preposition), r(Determiner), r(Adjective), r(NounSg), r(Determiner), r(NounSg), r(VerbPast),
    ], s);
}
