// patterns/purpose_infinitive.rs - Non-finite purpose adjuncts ("in order to ...")
// and the bare "to"-infinitive of purpose.
// "He came to help", "She left to catch the train", "I study to learn",
// "We stopped to rest", "They work to live".
//
// Tagging notes: "to" → Preposition; the following base verb → VerbBase (or, when
// the word is also a noun, NounSg — "to help" gives help:NounSg). Both realizations
// are covered. The matrix clause carries normal agreement. All are COMPLETE
// SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // SUBJECT + PAST VERB + to + purpose
    // "She left to catch the train", "He came to help"
    // =========================================================
    lexicon.add_pattern_with_purpose("purp_past_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_past_to_noun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_past_to_verb_obj", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_past_to_verb_noun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(VerbBase), r(NounPl),
    ], s.clone());

    // =========================================================
    // SUBJECT + PRESENT VERB + to + purpose
    // "I study to learn", "They work to live"
    // =========================================================
    lexicon.add_pattern_with_purpose("purp_pl_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_pl_to_verb_obj", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_sg_to_verb", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_sg_to_verb_obj", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // NP subject + verb + to + purpose
    // "The team trained to win", "The student studied to pass"
    // =========================================================
    lexicon.add_pattern_with_purpose("purp_npsubj_past_to_verb", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_npsubj_past_to_verb_obj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // SUBJECT + VERB + OBJECT + to + purpose
    // "I bought a ticket to travel", "She saved money to retire"
    // =========================================================
    lexicon.add_pattern_with_purpose("purp_past_obj_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_past_objnoun_to_verb", vec![
        r(PronounSubj), r(VerbPast), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // "in order to" / "so as to" — fronted or medial purpose
    // "He worked hard in order to succeed" (in:Prep order:NounSg to:Prep verb)
    // =========================================================
    lexicon.add_pattern_with_purpose("purp_inorderto_verb", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purp_inorderto_pl_verb", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(NounSg), r(Preposition), r(VerbBase),
    ], s);
}
