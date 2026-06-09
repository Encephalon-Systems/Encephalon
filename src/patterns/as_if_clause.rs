// patterns/as_if_clause.rs - "as if" / "as though" manner-comparison clauses.
// "He acts as if he knew", "She looks as though she slept",
// "They behaved as if nothing happened".
//
// Tagging notes: "as if" and "as though" resolve to two consecutive Conjunctions
// (as → Conjunction, if/though → Conjunction). The matrix verb keeps its agreement;
// the embedded clause is past (counterfactual) or present. All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // SUBJ + VERB + as if/though + SUBJ + VERB
    lexicon.add_pattern_with_purpose("asif_sg_subj_vpast", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_pl_subj_vpast", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_past_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_sg_subj_be_adj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_pl_subj_be_adj", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_sg_subj_vpast_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // copular matrix: "He looks as if he is ill"
    lexicon.add_pattern_with_purpose("asif_be_adj_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_be_subj_be_adj", vec![
        r(PronounSubj), r(VerbBe), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("asif_detnoun_sg_subj_vpast", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_detnoun_pl_subj_vpast", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // "It is as if SUBJ VERB"
    lexicon.add_pattern_with_purpose("asif_it_be_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // embedded clause with object
    lexicon.add_pattern_with_purpose("asif_sg_subj_vpast_pronobj", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_past_subj_vpast_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_sg_adv_subj_vpast", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("asif_pl_subj_vpast_adv", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPast), r(Adverb),
    ], s);
}
