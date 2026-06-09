// patterns/get_passive.rs - The "get"-passive (informal passive with get + past
// participle).
// "He got arrested", "She got promoted", "They got married",
// "He got fired by the boss", "The window got broken".
//
// Tagging notes: "got" → VerbPast (exempt from the agreement walk); present "gets"
// → VerbSg, "get" → VerbBase/VerbPl; the participle → VerbPast. Optional by-agent
// is a normal PP. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // PAST "got + participle"
    // "He got arrested", "They got married"
    // =========================================================
    lexicon.add_pattern_with_purpose("getpass_past_pp", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_past_pp_adv", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_past_pp_by_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_past_pp_by_pron", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Preposition), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_past_pp_pp", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // NP subject: "The window got broken", "The team got beaten"
    lexicon.add_pattern_with_purpose("getpass_np_past_pp", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_np_past_pp_by_det_noun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(VerbPast), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // PRESENT "gets / get + participle"
    // "He gets paid weekly", "They get distracted easily"
    // =========================================================
    lexicon.add_pattern_with_purpose("getpass_sg_pp", vec![
        r(PronounSubj), r(VerbSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_sg_pp_adv", vec![
        r(PronounSubj), r(VerbSg), r(VerbPast), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_pl_pp", vec![
        r(PronounSubj), r(VerbPl), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_pl_pp_adv", vec![
        r(PronounSubj), r(VerbPl), r(VerbPast), r(Adverb),
    ], s.clone());

    // =========================================================
    // MODAL / FUTURE "will get + participle"
    // "He will get caught", "You might get hurt"
    // =========================================================
    lexicon.add_pattern_with_purpose("getpass_modal_get_pp", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_modal_get_pp_adv", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(VerbPast), r(Adverb),
    ], s.clone());

    // =========================================================
    // "get + object + participle" (causative-passive)
    // "I got my hair cut", "She got the car fixed"
    // =========================================================
    lexicon.add_pattern_with_purpose("getpass_caus_past_det_noun_pp", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("getpass_caus_pl_det_noun_pp", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(VerbPast),
    ], s);
}
