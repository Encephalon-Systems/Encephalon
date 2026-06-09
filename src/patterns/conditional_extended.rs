// patterns/conditional_extended.rs - Conditional clauses beyond plain "if".
// "Unless you hurry we will leave", "Provided that you agree we proceed",
// "Even if it rains we will go", "If I were you I would leave",
// "If I had known I would have left".
// Covers unless / provided (that) / even if, plus second- and third-conditional
// shapes. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // UNLESS / PROVIDED — fronted subordinate clause
    // =========================================================

    lexicon.add_pattern_with_purpose("condx_front_subj_vpl_main_modal_verb", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_front_subj_vpl_main_vpl", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_front_subj_be_adj_main_modal_verb", vec![
        r(Conjunction), r(PronounSubj), r(VerbBe), r(Adjective),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_front_subj_modal_verb_main_modal_verb", vec![
        r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbPl),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    // =========================================================
    // PROVIDED THAT / EVEN IF — two stacked subordinators
    // =========================================================

    lexicon.add_pattern_with_purpose("condx_front_dconj_subj_vpl_main_vpl", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_front_dconj_subj_vsg_main_modal_verb", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbSg),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_front_dconj_subj_vpl_main_modal_verb", vec![
        r(Conjunction), r(Conjunction), r(PronounSubj), r(VerbPl),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    // =========================================================
    // TRAILING SUBORDINATE CLAUSE
    // =========================================================

    lexicon.add_pattern_with_purpose("condx_main_modal_verb_trail_subj_vpl", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_main_vpl_trail_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_main_modal_verb_trail_dconj_subj_vsg", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Conjunction), r(Conjunction),
        r(PronounSubj), r(VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_main_modal_be_adj_trail_subj_vpl", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBe), r(Adjective),
        r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // =========================================================
    // SECOND CONDITIONAL: "If I knew I would help"
    // (The subjunctive "If I were you ..." is intentionally omitted: the agreement
    // checker treats singular-subject "were" as an error.)
    // =========================================================

    lexicon.add_pattern_with_purpose("condx_if_subj_vpast_main_modal_verb", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_if_subj_vpast_noun_main_modal_verb", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(NounSg),
        r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("condx_main_modal_verb_trail_if_subj_vpast", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // =========================================================
    // THIRD CONDITIONAL: "If I had known I would have left"
    // =========================================================

    lexicon.add_pattern_with_purpose("condx_if_subj_had_pp_main_modal_have_pp", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(VerbPast),
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(VerbPast),
    ], s);
}
