// patterns/middle_voice.rs - middle/mediopassive "X VERBs ADV" (the subject is the
// understood patient).
//   "The book reads well." / "The shirt washes easily." / "These cars sell fast."
//
// Tagging: NP subject + finite verb + manner adverb (the adverb is obligatory for
// the middle reading). COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("midv_detnoun_vsg_adv", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_detnounpl_vpl_adv", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_this_noun_vsg_adv", vec![
        r(PronounSubj), r(NounSg), r(VerbSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_det_adj_noun_vsg_adv", vec![
        r(Determiner), r(Adjective), r(NounSg), r(VerbSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_detnoun_vsg_adv_adv", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Adverb), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_nounpl_vpl_adv", vec![
        r(NounPl), r(VerbPl), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_detnoun_vsg_prep_detnoun_adv", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Preposition), r(Determiner), r(NounSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("midv_this_noun_aux_vbase_adv", vec![
        r(PronounSubj), r(NounSg), r(Auxiliary), r(VerbBase), r(Adverb),
    ], s);
}
