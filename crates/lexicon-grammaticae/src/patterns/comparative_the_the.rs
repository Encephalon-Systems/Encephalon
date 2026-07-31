// patterns/comparative_the_the.rs - proportional "the X-er, the Y-er" correlative.
// "The harder he tries the worse it gets", "The taller the better",
// "The more we have the more we want", "The sooner you start the sooner you finish".
//
// Tagging notes: each "the" → Determiner; the comparative → Adjective; each half is a
// (reduced) clause. Complements the existing comparative_correlative module with the
// short verbless and finite-clause variants the resolver tags here. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "The ADJ the NOUN" (verbless: "The taller the better")
    lexicon.add_pattern_with_purpose("thethe_adj_det_noun", vec![
        r(Determiner), r(Adjective), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_det_adj", vec![
        r(Determiner), r(Adjective), r(Determiner), r(Adjective),
    ], s.clone());

    // "The ADJ SUBJ VERB, the ADJ SUBJ VERB" (finite both halves)
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vsg_adj_subj_vsg", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg), r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vpl_adj_subj_vpl", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbPl), r(Determiner), r(Adjective), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vpast_adj_subj_vpast", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vsg_adj_subj_vsg2", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg), r(Determiner), r(Adjective), r(PronounSubj), r(VerbBe),
    ], s.clone());

    // "The more SUBJ VERB, the more SUBJ VERB" (more → Adjective/Adverb)
    lexicon.add_pattern_with_purpose("thethe_more_subj_vpl_more_subj_vpl", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbPl), r(Determiner), r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_more_subj_vsg_more_subj_vsg", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbSg), r(Determiner), r(Adverb), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // "The ADJ SUBJ VERB, the ADJ NOUN VERB" (mixed subjects)
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vsg_adj_subj_vbe_adj", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg), r(Determiner), r(Adjective), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_detnoun_vsg_adj_detnoun_vsg", vec![
        r(Determiner), r(Adjective), r(Determiner), r(NounSg), r(VerbSg), r(Determiner), r(Adjective), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());

    // "The ADJ the ADJ SUBJ VERB" (first half verbless)
    lexicon.add_pattern_with_purpose("thethe_adj_adj_subj_vsg", vec![
        r(Determiner), r(Adjective), r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vpl_adj_det_noun", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbPl), r(Determiner), r(Adjective), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_adj_subj_vsg_obj_adj_subj_vsg", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("thethe_more_subj_vpl_adj_subj_vsg", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbPl), r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg),
    ], s);
}
