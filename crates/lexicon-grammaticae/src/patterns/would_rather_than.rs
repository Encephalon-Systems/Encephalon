// patterns/would_rather_than.rs - preference "would rather X than Y".
//   "I would rather walk than drive." / "She would rather stay than go."
//
// Tagging: "would" -> Auxiliary, "rather" -> Adverb, then the preferred option,
// "than" -> Preposition, then the rejected option. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("wrt_subj_would_rather_n_than_n", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(NounSg), r(Preposition), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wrt_subj_would_rather_base_than_base", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbBase), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wrt_subj_would_rather_base_obj_than_base_obj", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbBase), r(Determiner), r(NounSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wrt_subj_would_rather_base_detnoun", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wrt_subj_would_rather_adj_than_adj", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(Adjective), r(Preposition), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wrt_detnoun_would_rather_n_than_n", vec![
        r(Determiner), r(NounSg), r(Auxiliary), r(Adverb), r(NounSg), r(Preposition), r(NounSg),
    ], s.clone());
    // "would rather SUBJ verb" (clausal complement): "I would rather you stayed"
    lexicon.add_pattern_with_purpose("wrt_subj_would_rather_subj_vpast", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wrt_subj_would_sooner_base_than_base", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(NounSg), r(Preposition), r(VerbBase),
    ], s);
}
