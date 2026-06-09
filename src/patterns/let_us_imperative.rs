// patterns/let_us_imperative.rs - first-person-plural hortative "let us / let's".
// "Let us go home", "Let us not argue", "Let us begin", "Let us help them".
//
// Tagging notes: "let" → VerbBase, "us" → PronounObj, optional "not" → Adverb, the
// lexical verb → VerbBase/VerbPl. COMPLETE SENTENCES (hortatives).

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "Let us VERB (home/place)"
    lexicon.add_pattern_with_purpose("letus_vbase_vpl_noun", vec![
        r(VerbBase), r(PronounObj), r(VerbPl), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_vbase", vec![
        r(VerbBase), r(PronounObj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_vpl", vec![
        r(VerbBase), r(PronounObj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_vbase_det_noun", vec![
        r(VerbBase), r(PronounObj), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_vpl_det_noun", vec![
        r(VerbBase), r(PronounObj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // "Let us not VERB"
    lexicon.add_pattern_with_purpose("letus_not_vbase", vec![
        r(VerbBase), r(PronounObj), r(Adverb), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_not_vpl", vec![
        r(VerbBase), r(PronounObj), r(Adverb), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_not_vbase_det_noun", vec![
        r(VerbBase), r(PronounObj), r(Adverb), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // "Let us VERB pronoun-object"
    lexicon.add_pattern_with_purpose("letus_vbase_pronobj", vec![
        r(VerbBase), r(PronounObj), r(VerbBase), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vpl_pronobj", vec![
        r(VerbBase), r(PronounObj), r(VerbPl), r(PronounObj),
    ], s.clone());

    // "Let us VERB ADV" / with PP
    lexicon.add_pattern_with_purpose("letus_vbase_adv", vec![
        r(VerbBase), r(PronounObj), r(VerbBase), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_prep_det_noun", vec![
        r(VerbBase), r(PronounObj), r(VerbBase), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // "Let me VERB" (first-person singular hortative)
    lexicon.add_pattern_with_purpose("letme_vbase", vec![
        r(VerbBase), r(PronounObj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_to_vbase", vec![
        r(VerbBase), r(PronounObj), r(VerbBase), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("letus_vbase_det_adj_noun", vec![
        r(VerbBase), r(PronounObj), r(VerbBase), r(Determiner), r(Adjective), r(NounSg),
    ], s);
}
