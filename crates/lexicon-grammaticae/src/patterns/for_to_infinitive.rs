// patterns/for_to_infinitive.rs - The "for + NP + to-infinitive" construction,
// where the infinitive has its own overt subject introduced by "for".
// "It is easy for him to win", "I waited for her to arrive",
// "It is time for us to leave", "She arranged for them to meet".
//
// Tagging notes: "for" → Conjunction here, the NP subject after it → PronounObj
// (or a determiner+noun), "to" → Preposition, the verb → VerbBase/VerbPl. The
// matrix clause keeps its own agreement. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // EXTRAPOSED "It is ADJ for NP to VERB"
    // "It is easy for him to win", "It is hard for us to agree"
    // =========================================================
    lexicon.add_pattern_with_purpose("forto_it_be_adj_for_pron_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_it_be_adj_for_pron_to_vpl", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounObj), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_it_be_adj_for_np_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_it_be_adj_for_pron_to_verb_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // "It is time / It is NOUN for NP to VERB"
    // "It is time for us to leave"
    // =========================================================
    lexicon.add_pattern_with_purpose("forto_it_be_noun_for_pron_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(NounSg), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_it_be_det_noun_for_pron_to_verb", vec![
        r(PronounSubj), r(VerbBe), r(Determiner), r(NounSg), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // VERB + "for NP to VERB" complement
    // "I waited for her to arrive", "She arranged for them to meet"
    // =========================================================
    lexicon.add_pattern_with_purpose("forto_vpast_for_pron_to_vpl", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounObj), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_vpast_for_pron_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_vpl_for_pron_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_vpast_for_np_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // FRONTED "For NP to VERB ..." subject clause
    // "For us to win is hard", "For him to leave would be sad"
    // =========================================================
    lexicon.add_pattern_with_purpose("forto_subj_for_pron_to_verb_be_adj", vec![
        r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_subj_for_pron_to_verb_modal", vec![
        r(Conjunction), r(PronounObj), r(Preposition), r(VerbBase), r(Auxiliary), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("forto_subj_for_np_to_verb_be_adj", vec![
        r(Conjunction), r(Determiner), r(NounSg), r(Preposition), r(VerbBase), r(VerbBe), r(Adjective),
    ], s);
}
