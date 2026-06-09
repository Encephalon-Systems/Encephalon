// patterns/reflexive_emphatic.rs - Reflexive/reciprocal objects and emphatic "do"
// "She hurt herself", "They helped each other", "I do like it", "She does work hard"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // REFLEXIVE OBJECT (myself, herself, themselves -> PronounObj)
    // "She hurt herself", "I taught myself"
    // =========================================================

    lexicon.add_pattern_with_purpose("refl_sg3_past_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("refl_subj_past_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    // Base/plural-form verbs that double as past ("hurt", "cut", "set"):
    // "She hurt herself", "They cut themselves". VerbBase slot so the past reading
    // is not rejected by present-tense subject agreement.
    lexicon.add_pattern_with_purpose("refl_subj_base_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbBase), r(WordType::PronounObj),
    ], s.clone());

    // "She hurt herself badly" (with adverb)
    lexicon.add_pattern_with_purpose("refl_sg3_past_pron_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Adverb),
    ], s.clone());

    // "He talks to himself" (reflexive in PP)
    lexicon.add_pattern_with_purpose("refl_sg3_verb_prep_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::PronounObj),
    ], s.clone());

    // "I did it myself" (emphatic reflexive after object)
    lexicon.add_pattern_with_purpose("refl_subj_past_pron_pron", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // RECIPROCAL: "each other", "one another" (-> PronounObj / Determiner+Adj)
    // "They helped each other", "We love one another"
    // =========================================================

    lexicon.add_pattern_with_purpose("recip_subj_past_det_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("recip_subj_verb_det_noun_rec", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // EMPHATIC DO: "I do like it", "She does work hard"
    // (do/does/did = Auxiliary, then base verb)
    // =========================================================

    lexicon.add_pattern_with_purpose("emph_do_subj_aux_verb_pron", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("emph_do_sg3_aux_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("emph_do_subj_aux_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // "I did finish the work" (emphatic past)
    lexicon.add_pattern_with_purpose("emph_do_subj_did_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // EMPHATIC REFLEXIVE SUBJECT-DOUBLING
    // "I myself saw it" (subject + reflexive + verb + object)
    // =========================================================

    lexicon.add_pattern_with_purpose("emph_subj_pron_past_pron", vec![
        r(WordType::PronounSubj), r(WordType::PronounObj), r(WordType::VerbPast),
        r(WordType::PronounObj),
    ], s);
}
