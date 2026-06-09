// patterns/so_as_to_infinitive.rs - purpose "so as to VERB" infinitival adjunct.
//   "She left early so as to catch the train." / "He whispered so as not to wake them."
//
// Tagging: "so" -> Conjunction, "as" -> Conjunction, "to" -> Preposition, base verb,
// completing a purpose phrase on a finite main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("sati_subj_vpast_adv_so_as_to_base_detnoun", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sati_subj_vpast_so_as_to_base_detnoun", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sati_detnoun_vpast_so_as_to_base_detnoun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sati_subj_vsg_so_as_to_base_detnounpl", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase), r(Determiner), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sati_subj_vpast_so_as_to_base", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sati_subj_aux_base_so_as_to_base_detnoun", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    // "in order to VERB" — "in" Preposition, "order" NounSg, "to" Preposition
    lexicon.add_pattern_with_purpose("sati_subj_vpast_in_order_to_base_detnoun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sati_subj_vpast_adv_so_as_to_base", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Conjunction), r(Conjunction), r(Preposition), r(VerbBase),
    ], s);
}
