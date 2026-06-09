// patterns/however_adj_clause.rs - concessive "however ADJ/ADV SUBJ VERB, ..." clauses.
//   "However hard he tried, he failed." / "However fast she ran, she lost."
//
// Tagging: "however" -> Adverb, then an Adjective/Adverb degree word, then a finite
// clause, then the main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("hac_however_adj_subj_past_subj_past", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hac_however_adj_subj_sg_subj_sg", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hac_however_adj_subj_aux_base_subj_past", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(Auxiliary), r(VerbBase), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hac_however_adv_subj_past_subj_past", vec![
        r(Adverb), r(Adverb), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hac_however_adj_detnoun_past_detnoun_past", vec![
        r(Adverb), r(Adjective), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hac_however_adj_subj_past_subj_aux_base", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbPast), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    // "however much SUBJ verb"
    lexicon.add_pattern_with_purpose("hac_however_much_subj_past_subj_past", vec![
        r(Adverb), r(NounSg), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("hac_however_adj_subj_be_subj_past", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbBe), r(PronounSubj), r(VerbPast),
    ], s);
}
