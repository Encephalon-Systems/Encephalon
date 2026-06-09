// patterns/in_order_that.rs - purpose "in order that SUBJ MODAL VERB" finite clauses.
//   "He spoke slowly in order that all could hear."
//   "We left early in order that we might arrive on time."
//
// Tagging: "in" -> Preposition, "order" -> NounSg, "that" -> Conjunction, then a
// finite (usually modal) clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("iot_subj_vpast_adv_in_order_that_noun_aux_base", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(NounSg), r(Conjunction), r(NounSg), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("iot_subj_vpast_in_order_that_subj_aux_base", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("iot_detnoun_vpast_in_order_that_subj_aux_base", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("iot_subj_vpast_obj_in_order_that_subj_aux_base", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("iot_subj_aux_base_in_order_that_subj_aux_base", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Preposition), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    // "so that SUBJ MODAL VERB" purpose variant ("so" -> Conjunction)
    lexicon.add_pattern_with_purpose("iot_subj_vpast_adv_so_that_subj_aux_base", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("iot_subj_vpast_in_order_that_subj_aux_base_obj", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("iot_subj_vpast_adv_in_order_that_subj_aux_base", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s);
}
