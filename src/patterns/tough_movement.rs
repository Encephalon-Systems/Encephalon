// patterns/tough_movement.rs - "Tough"-movement: a subject raised from the object
// of a result infinitive after a tough-class adjective.
// "He is hard to please", "The book is easy to read",
// "She is difficult to understand", "This problem is impossible to solve".
//
// Tagging notes: the tough adjective (hard/easy/difficult/impossible) → Adjective,
// "to" → Preposition, the gapped transitive verb → VerbBase/VerbPl. The matrix
// copula agrees with the surface subject. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // pronoun subject: "He is hard to please"
    // (the result verb resolves to VerbBase or VerbPl)
    // =========================================================
    lexicon.add_pattern_with_purpose("tough_pron_be_adj_to_vbase", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_pron_be_adj_to_vpl", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_pron_be_adv_adj_to_vbase", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // determiner-noun subject: "The book is easy to read"
    // =========================================================
    lexicon.add_pattern_with_purpose("tough_detnoun_be_adj_to_vbase", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_detnoun_be_adj_to_vpl", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_detadjnoun_be_adj_to_vbase", vec![
        r(Determiner), r(Adjective), r(NounSg), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_detnoun_pl_be_adj_to_vbase", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // with a result-verb object/particle: "It is hard to put down"
    // =========================================================
    lexicon.add_pattern_with_purpose("tough_pron_be_adj_to_verb_particle", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_pron_be_adj_to_verb_pp", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // extraposed "It is ADJ to VERB NP" (the non-raised source frame)
    // "It is easy to read this book"
    // =========================================================
    lexicon.add_pattern_with_purpose("tough_it_be_adj_to_verb_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_it_be_adj_to_verb_pron", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase), r(PronounObj),
    ], s.clone());

    // =========================================================
    // "take ADJ to" / cost frames: "He is good to work with"
    // =========================================================
    lexicon.add_pattern_with_purpose("tough_pron_be_adj_to_verb_with", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(VerbBase), r(Preposition),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tough_detnoun_be_adj_to_vpl_obj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Preposition), r(VerbPl), r(PronounObj),
    ], s);
}
