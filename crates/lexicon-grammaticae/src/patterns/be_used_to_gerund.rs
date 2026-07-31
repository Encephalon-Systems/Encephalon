// patterns/be_used_to_gerund.rs - "be used to / be accustomed to + gerund/NP".
// "She is used to working late", "I am used to the noise",
// "They are accustomed to hard work", "He got used to waking early".
//
// Tagging notes: "used" → VerbPast, "to" → Preposition, the gerund → VerbIng. The
// copula carries agreement. Distinct from "used to + base" (habitual past).
// All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ is used to VERBing (adv)"
    lexicon.add_pattern_with_purpose("usedto_be_used_to_ving_adv", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_be_used_to_ving", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_be_used_to_ving_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_be_used_to_ving_pronobj", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng), r(PronounObj),
    ], s.clone());

    // "SUBJ is used to NP"
    lexicon.add_pattern_with_purpose("usedto_be_used_to_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_be_used_to_det_adj_noun", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_be_used_to_noun", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(NounSg),
    ], s.clone());

    // "SUBJ got used to ..."
    lexicon.add_pattern_with_purpose("usedto_got_used_to_ving", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_got_used_to_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("usedto_detnoun_be_used_to_ving", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_detnoun_be_used_to_det_noun", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // "be accustomed to" follows the same shape (accustomed → VerbPast)
    lexicon.add_pattern_with_purpose("usedto_accustomed_to_det_adj_noun", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_accustomed_to_ving", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng), r(Adverb),
    ], s.clone());

    // gerund + object
    lexicon.add_pattern_with_purpose("usedto_be_used_to_ving_det_noun_pl", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng), r(Determiner), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("usedto_be_used_to_ving_adv2", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbIng), r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
