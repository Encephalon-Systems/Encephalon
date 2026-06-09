// patterns/degree_inversion.rs - subject-verb inversion after a fronted degree element.
// "So tired was he that he slept", "Little did he know", "So great was the noise that we left".
//
// Tagging notes: fronted "so" → Adverb followed by the Adjective, then inverted copula
// (VerbBe) + subject; "little"/"so much" fronting → Adjective + VerbPast + subject + verb.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "So ADJ was SUBJ that SUBJ VERB"
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_subj_that_subj_vpast", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(PronounSubj), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_subj_that_subj_vsg", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(PronounSubj), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_subj_that_subj_vpl", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(PronounSubj), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // "So ADJ was DET NOUN that SUBJ VERB"
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_det_noun_that_subj_vpast", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_det_noun_that_subj_vpl", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // "Little did SUBJ VERB" (Little → Adjective, did → VerbPast)
    lexicon.add_pattern_with_purpose("deginv_little_vpast_subj_vpl", vec![
        r(Adjective), r(VerbPast), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_little_vpast_subj_vbase", vec![
        r(Adjective), r(VerbPast), r(PronounSubj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_little_vpast_subj_vpl_obj", vec![
        r(Adjective), r(VerbPast), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_little_vpast_detnoun_vpl", vec![
        r(Adjective), r(VerbPast), r(Determiner), r(NounSg), r(VerbPl),
    ], s.clone());

    // "So ADV did SUBJ VERB" (manner degree fronting)
    lexicon.add_pattern_with_purpose("deginv_so_adv_vpast_subj_vpl", vec![
        r(Adverb), r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // "So ADJ was SUBJ" without that-clause
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_subj", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_det_noun", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    // "So ADJ was SUBJ that SUBJ VERB OBJECT"
    lexicon.add_pattern_with_purpose("deginv_so_adj_be_subj_that_subj_vpast_obj", vec![
        r(Adverb), r(Adjective), r(VerbBe), r(PronounSubj), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_so_adv_adj_be_subj", vec![
        r(Adverb), r(Adverb), r(Adjective), r(VerbBe), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("deginv_little_vpast_subj_prep_det_noun", vec![
        r(Adjective), r(VerbPast), r(PronounSubj), r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
