// patterns/imperative_expanded.rs - Politeness-marked, negative, and first-person
// ("let's") imperatives, plus adverb-introduced commands.
// "Please sit down", "Let us go", "Do not worry", "Always tell the truth",
// "Never give up", "Let me help you", "Please be quiet".
//
// Tagging notes: "please" → VerbBase, "let" → VerbBase + PronounObj ("us"/"me"),
// the negative imperative uses do-support ("do" → VerbPl, "not" → Adverb).
// Fronted frequency adverbs (always/never) precede the bare verb. All are
// COMPLETE SENTENCES (imperatives).

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // "PLEASE" + imperative
    // "Please sit down", "Please be quiet", "Please help me"
    // =========================================================
    lexicon.add_pattern_with_purpose("imper_please_verb", vec![
        r(VerbBase), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_please_verb_particle", vec![
        r(VerbBase), r(VerbBase), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_please_be_adj", vec![
        r(VerbBase), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_please_verb_obj", vec![
        r(VerbBase), r(VerbBase), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_please_verb_det_noun", vec![
        r(VerbBase), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // "LET" first-person imperative
    // "Let us go", "Let me help you", "Let us not argue"
    // =========================================================
    lexicon.add_pattern_with_purpose("imper_let_obj_verb", vec![
        r(VerbBase), r(PronounObj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_let_obj_verb_obj", vec![
        r(VerbBase), r(PronounObj), r(VerbPl), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_let_obj_verb_det_noun", vec![
        r(VerbBase), r(PronounObj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_let_obj_not_verb", vec![
        r(VerbBase), r(PronounObj), r(Adverb), r(VerbPl),
    ], s.clone());

    // =========================================================
    // NEGATIVE imperative (do-support)
    // "Do not worry", "Don't be late" (don't → handled where it resolves)
    // =========================================================
    lexicon.add_pattern_with_purpose("imper_donot_verb", vec![
        r(VerbPl), r(Adverb), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_donot_be_adj", vec![
        r(VerbPl), r(Adverb), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_donot_verb_obj", vec![
        r(VerbPl), r(Adverb), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // FRONTED ADVERB + bare imperative
    // "Always tell the truth", "Never give up", "Quickly close the door"
    // =========================================================
    lexicon.add_pattern_with_purpose("imper_adv_verb_det_noun", vec![
        r(Adverb), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_adv_verb_particle", vec![
        r(Adverb), r(VerbPl), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_adv_verb", vec![
        r(Adverb), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_adv_be_adj", vec![
        r(Adverb), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // EMPHATIC / tag-softened imperative
    // "Do sit down", "Do come in"
    // =========================================================
    lexicon.add_pattern_with_purpose("imper_do_verb_particle", vec![
        r(VerbPl), r(VerbBase), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("imper_do_verb_obj", vec![
        r(VerbPl), r(VerbBase), r(Determiner), r(NounSg),
    ], s);
}
