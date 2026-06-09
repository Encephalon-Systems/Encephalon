// patterns/as_long_as_clause.rs - conditional/proportion "as long as SUBJ ..." clauses.
//   "You can stay as long as you behave."
//   "It works as long as the power lasts."
//
// Tagging: "as" -> Adverb, "long" -> Adjective, "as" -> Conjunction, then a finite
// clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // main "SUBJ aux verb" + "as long as SUBJ verb"
    lexicon.add_pattern_with_purpose("ala_subj_aux_base_obj_clause", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Adverb), r(Adjective), r(Conjunction), r(PronounObj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ala_subj_aux_base_subj_clause", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ala_subj_vsg_detnoun_clause", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ala_detnoun_vsg_subj_clause", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ala_subj_aux_base_obj_clause_aux", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // fronted: "As long as SUBJ verb, SUBJ aux verb"
    lexicon.add_pattern_with_purpose("ala_front_subj_clause_subj_aux_base", vec![
        r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("ala_front_detnoun_clause_subj_aux", vec![
        r(Adverb), r(Adjective), r(Conjunction), r(Determiner), r(NounSg), r(VerbSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    // "so long as" — "so" also resolves Adverb
    lexicon.add_pattern_with_purpose("ala_so_subj_aux_base_subj_clause", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Adverb), r(Adverb), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s);
}
