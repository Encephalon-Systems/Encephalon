// patterns/with_absolute.rs - "with NP V-ing/PP" absolute (augmented) constructions.
//   "With the sun setting, we headed home." / "With the work done, she relaxed."
//   "With everyone watching, he froze."
//
// Tagging: "with" -> Preposition, then an NP, then a participial/adjectival/PP
// predicate, then the main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("wabs_with_detnoun_noun_subj_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_ving_subj_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbIng), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_vpast_subj_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_adj_subj_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_prep_detnoun_subj_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_noun_subj_vpast_obj", vec![
        r(Preposition), r(Determiner), r(NounSg), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    // trailing bare directional noun ("... we headed home")
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_noun_subj_vpast_noun", vec![
        r(Preposition), r(Determiner), r(NounSg), r(NounSg), r(PronounSubj), r(VerbPast), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_ving_subj_vpast_noun", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbIng), r(PronounSubj), r(VerbPast), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("wabs_with_detnoun_ving_detnoun_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbIng), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    // trailing absolute: "She left, with the dog following"
    lexicon.add_pattern_with_purpose("wabs_subj_vpast_with_detnoun_ving", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(VerbIng),
    ], s);
}
