// patterns/comparative_than_clause.rs - comparative + "than" + clause/standard.
// "He runs faster than I do", "She works harder than ever",
// "He is taller than his brother", "They earn more than we expected".
//
// Tagging notes: a comparative adverb/adjective such as "faster"/"harder" resolves
// to Adjective; "than" → Preposition; "ever" → Adverb; a following clause is
// SUBJ + (auxiliary/verb). All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // SUBJ VERB COMPARATIVE than SUBJ AUX/VERB
    lexicon.add_pattern_with_purpose("cmpthan_sg_adj_than_subj_vpl", vec![
        r(PronounSubj), r(VerbSg), r(Adjective), r(Preposition), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_sg_adj_than_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Adjective), r(Preposition), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_past_adj_than_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(Preposition), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_pl_adj_than_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Adjective), r(Preposition), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // SUBJ VERB COMPARATIVE than ever / than before (adverbial standard)
    lexicon.add_pattern_with_purpose("cmpthan_sg_adj_than_adv", vec![
        r(PronounSubj), r(VerbSg), r(Adjective), r(Preposition), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_pl_adj_than_adv", vec![
        r(PronounSubj), r(VerbPl), r(Adjective), r(Preposition), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_past_adj_than_adv", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(Preposition), r(Adverb),
    ], s.clone());

    // SUBJ VERB more than SUBJ VERB ("She earns more than he does")
    lexicon.add_pattern_with_purpose("cmpthan_sg_more_than_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_pl_more_than_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Preposition), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_past_more_than_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // det+noun subjects
    lexicon.add_pattern_with_purpose("cmpthan_detnoun_sg_adj_than_subj_vsg", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Adjective), r(Preposition), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_detnoun_pl_adj_than_adv", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Adjective), r(Preposition), r(Adverb),
    ], s.clone());

    // comparative + than + NP standard ("He runs faster than me")
    lexicon.add_pattern_with_purpose("cmpthan_sg_adj_than_pronobj", vec![
        r(PronounSubj), r(VerbSg), r(Adjective), r(Preposition), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_sg_adj_than_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Adjective), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpthan_past_adj_than_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(Preposition), r(Determiner), r(NounSg),
    ], s);
}
