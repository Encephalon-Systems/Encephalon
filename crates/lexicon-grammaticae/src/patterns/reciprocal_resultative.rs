// patterns/reciprocal_resultative.rs - reciprocal "each other / one another" and
// resultative secondary predicates.
// "They love each other", "We help one another", "He painted the wall red",
// "She wiped the table clean", "The news drove them wild".
//
// Tagging notes: "each other"/"one another" → Determiner/Number + NounSg in object
// position; resultatives are VERB + OBJECT-NP + result Adjective. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // reciprocal "each other" (Determiner NounSg)
    lexicon.add_pattern_with_purpose("recip_subj_vpast_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("recip_detnounpl_vpl_det_noun", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("recip_detnounpl_vpast_det_noun", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // reciprocal "one another" (Number NounSg)
    lexicon.add_pattern_with_purpose("recip_subj_vpast_num_noun", vec![
        r(PronounSubj), r(VerbPast), r(Number), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("recip_subj_vsg_num_noun", vec![
        r(PronounSubj), r(VerbSg), r(Number), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("recip_detnounpl_vpl_num_noun", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Number), r(NounSg),
    ], s.clone());

    // reciprocal with preposition: "They rely on each other"
    lexicon.add_pattern_with_purpose("recip_subj_vpl_prep_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("recip_subj_vpl_prep_num_noun", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(Number), r(NounSg),
    ], s.clone());

    // resultative: VERB OBJECT result-adjective
    lexicon.add_pattern_with_purpose("result_subj_vpast_det_noun_adj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("result_subj_vsg_det_noun_adj", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("result_detnoun_vpast_det_noun_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("result_subj_vpast_pronobj_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("result_detnoun_vpast_pronobj_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(PronounObj), r(Adjective),
    ], s.clone());

    // resultative with adverbial particle: "He wiped the table down"
    lexicon.add_pattern_with_purpose("result_subj_vpast_det_noun_adv", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("result_subj_vpl_det_noun_adj", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Adjective),
    ], s);
}
