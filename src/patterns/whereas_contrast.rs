// patterns/whereas_contrast.rs - contrastive "..., whereas/while SUBJ ..." clauses.
//   "She likes tea, whereas he prefers coffee."
//   "The plan was bold, whereas the budget was small."
//
// Tagging: "whereas" -> Conjunction joining two finite clauses. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("whereas_subj_vsg_obj_subj_vsg_obj", vec![
        r(PronounSubj), r(VerbSg), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbSg), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whereas_subj_vsg_detnoun_subj_vsg_detnoun", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whereas_subj_be_adj_subj_be_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whereas_detnoun_be_adj_detnoun_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whereas_detnoun_vsg_detnoun_vsg", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whereas_subj_vpast_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // fronted "Whereas SUBJ verb, SUBJ verb"
    lexicon.add_pattern_with_purpose("whereas_front_subj_vsg_obj_subj_vsg_obj", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(NounSg), r(PronounSubj), r(VerbSg), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whereas_front_subj_be_adj_subj_be_adj", vec![
        r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s);
}
