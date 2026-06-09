// patterns/in_case_clause.rs - "in case" precautionary clauses.
// "In case it rains take an umbrella", "Take a map in case you get lost",
// "In case he calls tell him I left".
//
// Tagging notes: "in" → Preposition, "case" → NounSg; the clause that follows is a
// full finite clause, and the matrix is typically an imperative. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "In case SUBJ VERB, IMPERATIVE OBJECT"
    lexicon.add_pattern_with_purpose("incase_front_subj_vsg_imper_det_noun", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_front_subj_vpl_imper_det_noun", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbPl), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_front_subj_vpast_imper_det_noun", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbPast), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_front_subj_vsg_imper_pronobj", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg), r(VerbBase), r(PronounObj),
    ], s.clone());

    // "IMPERATIVE OBJECT in case SUBJ VERB"
    lexicon.add_pattern_with_purpose("incase_imper_det_noun_subj_vsg", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_imper_det_noun_subj_vpl", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(Preposition), r(NounSg), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_imper_pronobj_subj_vsg", vec![
        r(VerbBase), r(PronounObj), r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // declarative matrix: "I carry a phone in case it breaks"
    lexicon.add_pattern_with_purpose("incase_subj_vpl_obj_subj_vsg", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_subj_vsg_obj_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // "In case of NOUN, ..." (prepositional, no clause)
    lexicon.add_pattern_with_purpose("incase_of_noun_imper_det_noun", vec![
        r(Preposition), r(NounSg), r(Preposition), r(NounSg), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_of_noun_subj_vsg", vec![
        r(Preposition), r(NounSg), r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // with copular embedded clause
    lexicon.add_pattern_with_purpose("incase_front_subj_be_adj_imper_det_noun", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbBe), r(Adjective), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_front_subj_vsg_imper_adv", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg), r(VerbBase), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_imper_subj_vsg", vec![
        r(VerbBase), r(Preposition), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("incase_front_detnoun_vsg_imper_det_noun", vec![
        r(Preposition), r(NounSg), r(Determiner), r(NounSg), r(VerbSg), r(VerbBase), r(Determiner), r(NounSg),
    ], s);
}
