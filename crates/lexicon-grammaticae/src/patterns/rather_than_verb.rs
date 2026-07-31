// patterns/rather_than_verb.rs - "X rather than Y" balanced alternatives on verbs/phrases.
//   "We walked rather than drove." / "She laughed rather than cried."
//   "He stayed home rather than go out."
//
// Tagging: "rather" -> Adverb, "than" -> Preposition, flanking two parallel
// predicates. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("rtv_subj_vpast_rather_than_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rtv_subj_vsg_rather_than_vbase", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rtv_detnoun_vpast_rather_than_vpast", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(Preposition), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rtv_subj_vpast_obj_rather_than_vpast_obj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Adverb), r(Preposition), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rtv_subj_vpast_noun_rather_than_noun", vec![
        r(PronounSubj), r(VerbPast), r(NounSg), r(Adverb), r(Preposition), r(NounSg),
    ], s.clone());
    // fronted "Rather than VERB, SUBJ VERBed"
    lexicon.add_pattern_with_purpose("rtv_front_rather_than_vbase_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbBase), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rtv_front_rather_than_vbase_obj_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("rtv_subj_be_adj_rather_than_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Adverb), r(Preposition), r(Adjective),
    ], s);
}
