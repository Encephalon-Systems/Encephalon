// patterns/concessive_fronted.rs - fronted concessive clauses.
// "Though tired he worked", "Strange as it seems it works",
// "Tired though he was he continued", "Though he tried he failed".
//
// Tagging notes (from resolve_sentence): leading "though" → Conjunction; a fronted
// bare adjective resolves to Adjective; "adj as/though" puts the adjective first
// (Adjective Conjunction ...). The matrix clause keeps its own agreement. All are
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Though tired, MAIN" — fronted bare adjective + main clause
    lexicon.add_pattern_with_purpose("conc_though_adj_subj_vpast", vec![
        r(Conjunction), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_adj_subj_vsg", vec![
        r(Conjunction), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_adj_subj_vpl", vec![
        r(Conjunction), r(Adjective), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_adj_subj_aux_base", vec![
        r(Conjunction), r(Adjective), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_adj_det_noun_vpast", vec![
        r(Conjunction), r(Adjective), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // "Strange as it seems, MAIN" / "Tired though he was, MAIN" — adj-first
    lexicon.add_pattern_with_purpose("conc_adj_as_subj_vsg_subj_vsg", vec![
        r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_adj_as_subj_vsg_subj_vpl", vec![
        r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_adj_though_subj_be_subj_vpast", vec![
        r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBe), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_adj_though_subj_be_subj_vsg", vec![
        r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBe), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_adj_though_subj_be_subj_vpl", vec![
        r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBe), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_adj_though_subj_be_subj_aux_base", vec![
        r(Adjective), r(Conjunction), r(PronounSubj), r(VerbBe), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // "Though SUBJ VERB, MAIN" — full fronted finite concessive clause
    lexicon.add_pattern_with_purpose("conc_though_subj_vpast_subj_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_subj_vsg_subj_vsg", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_subj_vpl_subj_vpl", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_subj_be_adj_subj_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("conc_though_det_noun_vpast_subj_vpast", vec![
        r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s);
}
