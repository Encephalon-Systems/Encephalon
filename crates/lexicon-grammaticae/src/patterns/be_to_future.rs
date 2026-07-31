// patterns/be_to_future.rs - "be to" scheduled/obligation future.
//   "The president is to visit the city." / "You are to leave now." / "They were to meet at noon."
//
// Tagging: VerbBe + "to" (Preposition) + base verb, expressing arrangement or
// directive. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("btf_detnoun_be_to_base_detnoun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("btf_detnounpl_be_to_base_detnoun", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("btf_subj_be_to_base_detnoun", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("btf_subj_be_to_base_adv", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(VerbBase), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("btf_detnoun_be_to_base", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("btf_detnoun_be_to_base_prep_detnoun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Preposition), r(VerbBase), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("btf_subj_be_to_base_obj_prep_detnoun", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(VerbBase), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    // "be about to" handled elsewhere; here "be soon to", "be never to"
    lexicon.add_pattern_with_purpose("btf_detnoun_be_adv_to_base_detnoun", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s);
}
