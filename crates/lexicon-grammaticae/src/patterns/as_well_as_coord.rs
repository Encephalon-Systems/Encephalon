// patterns/as_well_as_coord.rs - additive "as well as" coordinating predicates/phrases.
//   "She sings as well as dances." / "He teaches as well as writes."
//   "The room is warm as well as bright."
//
// Tagging: "as" -> Adverb, "well" -> NounSg, "as" -> Conjunction, joining two
// parallel elements. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("awa_subj_vsg_awa_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(NounSg), r(Conjunction), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_subj_vsg_obj_awa_vsg_obj", vec![
        r(PronounSubj), r(VerbSg), r(NounSg), r(Adverb), r(NounSg), r(Conjunction), r(VerbSg), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_subj_be_adj_awa_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adverb), r(NounSg), r(Conjunction), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_detnoun_be_adj_awa_adj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Adverb), r(NounSg), r(Conjunction), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_subj_vpast_awa_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(NounSg), r(Conjunction), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_subj_vsg_detnoun_awa_detnoun", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Adverb), r(NounSg), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_subj_vsg_noun_awa_noun", vec![
        r(PronounSubj), r(VerbSg), r(NounPl), r(Adverb), r(NounSg), r(Conjunction), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("awa_detnoun_vsg_awa_vsg_obj", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Adverb), r(NounSg), r(Conjunction), r(VerbSg), r(Determiner), r(NounSg),
    ], s);
}
