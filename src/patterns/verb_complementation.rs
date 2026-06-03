// patterns/verb_complementation.rs - Object + complement constructions
// "I want you to leave", "She made him cry", "We let them go", "I saw her run"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // OBJECT + TO-INFINITIVE: "I want you to leave"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_subj_verb_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_sg3_verb_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_subj_past_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_sg3_past_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // Object + to-infinitive + object: "I asked her to bring the book"
    lexicon.add_pattern_with_purpose("vcomp_subj_past_pron_to_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // Noun object: "The boss told the workers to wait"
    lexicon.add_pattern_with_purpose("vcomp_det_noun_past_det_noun_to_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // BARE-INFINITIVE CAUSATIVES/PERCEPTION: "She made him cry", "I let her go"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_bare_sg3_past_pron_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_bare_subj_past_pron_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_bare_sg3_pres_pron_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::VerbPl),
    ], s.clone());

    // "I saw her run away" (with adverb/particle)
    lexicon.add_pattern_with_purpose("vcomp_bare_subj_past_pron_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // PERCEPTION + -ING: "I saw her running", "We heard them singing"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_ing_subj_past_pron_verbing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_ing_sg3_past_pron_verbing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::VerbIng),
    ], s.clone());

    // =========================================================
    // OBJECT + ADJECTIVE COMPLEMENT: "It made me happy", "We found it useful"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_adj_sg3_past_pron_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_adj_subj_past_pron_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_adj_det_noun_past_det_noun_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // OBJECT + AS + NOUN/ADJ: "They consider him a genius"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_subj_pres_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_sg3_pres_pron_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // WANT/NEED + NOUN + TO-INFINITIVE with full NP object
    // "I need the door to stay open"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_subj_pres_det_noun_to_verb_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // MODAL + OBJECT-CONTROL: "I would like you to come"
    // =========================================================

    lexicon.add_pattern_with_purpose("vcomp_modal_subj_verb_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("vcomp_modal_sg3_verb_pron_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());
}
