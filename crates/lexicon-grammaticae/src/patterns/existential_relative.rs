// patterns/existential_relative.rs - existential "there" + NP + relative clause.
// "There is a man who knows", "There are people who care",
// "There was a girl who sang", "There are students who study hard".
//
// Tagging notes: "there" → Adverb, the copula agrees with the pivot NP, "who"/"that"
// → PronounSubj heading the relative clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "There is DET NOUNsg who VERBsg"
    lexicon.add_pattern_with_purpose("exrel_is_det_noun_who_vsg", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_is_det_noun_who_vpast", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_is_det_adj_noun_who_vsg", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(Adjective), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_is_det_noun_who_vsg_obj", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());

    // "There are NOUNpl who VERBpl"
    lexicon.add_pattern_with_purpose("exrel_are_nounpl_who_vpl", vec![
        r(Adverb), r(VerbBe), r(NounPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_are_nounpl_who_vpast", vec![
        r(Adverb), r(VerbBe), r(NounPl), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_are_det_nounpl_who_vpl", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_are_adj_nounpl_who_vpl", vec![
        r(Adverb), r(VerbBe), r(Adjective), r(NounPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_are_nounpl_who_vpl_obj", vec![
        r(Adverb), r(VerbBe), r(NounPl), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // relative with copular predicate: "There is a man who is rich"
    lexicon.add_pattern_with_purpose("exrel_is_det_noun_who_be_adj", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_are_nounpl_who_be_adj", vec![
        r(Adverb), r(VerbBe), r(NounPl), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // "There is something that VERBs" / numeric pivot
    lexicon.add_pattern_with_purpose("exrel_is_noun_who_vsg", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_is_num_nounpl_who_vpl", vec![
        r(Adverb), r(VerbBe), r(Number), r(NounPl), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // relative with auxiliary: "There is a man who can help"
    lexicon.add_pattern_with_purpose("exrel_is_det_noun_who_aux_vbase", vec![
        r(Adverb), r(VerbBe), r(Determiner), r(NounSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exrel_are_nounpl_who_aux_vbase", vec![
        r(Adverb), r(VerbBe), r(NounPl), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s);
}
