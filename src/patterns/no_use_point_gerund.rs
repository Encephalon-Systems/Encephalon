// patterns/no_use_point_gerund.rs - "it is no use/good V-ing", "there is no point (in) V-ing".
//   "It is no use crying." / "There is no point waiting." / "There is no point in arguing."
//
// Tagging: "no" -> Interjection (negator), "use"/"point" -> NounSg, then a gerund
// (optionally "in" + gerund). COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("nupg_it_be_no_use_ving", vec![
        r(PronounSubj), r(VerbBe), r(Interjection), r(NounSg), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nupg_there_be_no_point_ving", vec![
        r(Adverb), r(VerbBe), r(Interjection), r(NounSg), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nupg_it_be_no_use_prep_ving", vec![
        r(PronounSubj), r(VerbBe), r(Interjection), r(NounSg), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nupg_there_be_no_point_prep_ving", vec![
        r(Adverb), r(VerbBe), r(Interjection), r(NounSg), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nupg_it_be_no_use_ving_detnoun", vec![
        r(PronounSubj), r(VerbBe), r(Interjection), r(NounSg), r(VerbIng), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nupg_there_be_no_point_ving_detnoun", vec![
        r(Adverb), r(VerbBe), r(Interjection), r(NounSg), r(VerbIng), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("nupg_it_be_no_use_prep_ving_detnoun", vec![
        r(PronounSubj), r(VerbBe), r(Interjection), r(NounSg), r(Preposition), r(VerbIng), r(Determiner), r(NounSg),
    ], s.clone());
    // past tense "It was no use ..."
    lexicon.add_pattern_with_purpose("nupg_there_was_no_point_ving", vec![
        r(Adverb), r(VerbBe), r(Interjection), r(NounSg), r(Preposition), r(VerbIng), r(Determiner), r(NounPl),
    ], s);
}
