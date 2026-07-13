// patterns/imperative_coordination.rs - imperative + "and/or" + consequence clause.
// "Work hard and you will succeed", "Hurry up or we will be late",
// "Leave now and catch the bus", "Study or you will fail".
//
// Tagging notes: the imperative verb → VerbBase/VerbPl; "and"/"or" → Conjunction;
// the second clause is a full finite clause (often with a modal Auxiliary).
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "VERB ADV and/or SUBJ will VERB"
    lexicon.add_pattern_with_purpose("impcoord_vpl_adj_conj_subj_aux_vbase", vec![
        r(VerbPl), r(Adjective), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vbase_adv_conj_subj_aux_vbase", vec![
        r(VerbBase), r(Adverb), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vpl_adv_conj_subj_aux_be_adv", vec![
        r(VerbBase), r(VerbPl), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBe), r(Adverb),
    ], s.clone());

    // "VERB OBJECT and/or SUBJ will VERB"
    lexicon.add_pattern_with_purpose("impcoord_vbase_det_noun_conj_subj_aux_vbase", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vbase_pronobj_conj_subj_aux_vbase", vec![
        r(VerbBase), r(PronounObj), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // "VERB ADV and/or SUBJ VERBpresent"
    lexicon.add_pattern_with_purpose("impcoord_vpl_adv_conj_subj_vpl", vec![
        r(VerbPl), r(Adverb), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vbase_adv_conj_subj_vsg", vec![
        r(VerbBase), r(Adverb), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // imperative + and + imperative ("Leave now and catch the bus")
    lexicon.add_pattern_with_purpose("impcoord_vbase_adv_conj_vbase_det_noun", vec![
        r(VerbBase), r(Adverb), r(Conjunction), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vpl_adv_conj_vpl_det_noun", vec![
        r(VerbPl), r(Adverb), r(Conjunction), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // bare imperative + or + consequence
    lexicon.add_pattern_with_purpose("impcoord_vbase_conj_subj_aux_vbase", vec![
        r(VerbBase), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vpl_conj_subj_aux_vbase", vec![
        r(VerbPl), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // phrasal imperative "Hurry up or ..."
    lexicon.add_pattern_with_purpose("impcoord_vbase_adv_conj_subj_aux_be_adj", vec![
        r(VerbBase), r(Adverb), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBe), r(Adjective),
    ], s.clone());
    // ... with an adverbial predicate ("Hurry up or we will be late" — "late"
    // deliberately resolves as an adverb, and the particle "up" as an adverb
    // since its spurious VerbPl sense was removed).
    lexicon.add_pattern_with_purpose("impcoord_vbase_adv_conj_subj_aux_be_adv", vec![
        r(VerbBase), r(Adverb), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBe), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vpl_obj_conj_subj_aux_vbase", vec![
        r(VerbPl), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vbase_conj_subj_vsg", vec![
        r(VerbBase), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("impcoord_vbase_det_noun_conj_subj_vsg", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s);
}
