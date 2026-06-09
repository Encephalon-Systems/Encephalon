// patterns/future_habitual.rs - "going to" futures and habitual/used-to past
// "I am going to leave", "She used to smoke", "We would walk to school"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // BE GOING TO + VERB
    // "I am going to leave", "She is going to study"
    // (going = VerbIng, to = Preposition)
    // =========================================================

    lexicon.add_pattern_with_purpose("fut_subj_be_going_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("fut_sg3_be_going_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // "I am going to read a book" (with object)
    lexicon.add_pattern_with_purpose("fut_subj_be_going_to_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // "She is going to be late" (going to + be + adj)
    lexicon.add_pattern_with_purpose("fut_sg3_be_going_to_be_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // Noun-phrase subject: "The train is going to arrive"
    lexicon.add_pattern_with_purpose("fut_det_noun_be_going_to_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // USED TO + VERB (habitual past)
    // "She used to smoke", "We used to live here"
    // (used = VerbPast, to = Preposition)
    // =========================================================

    lexicon.add_pattern_with_purpose("hab_sg3_usedto_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("hab_subj_usedto_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    // "We used to live here" (used to + verb + adverb)
    lexicon.add_pattern_with_purpose("hab_subj_usedto_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], s.clone());

    // "She used to play the piano" (used to + verb + object)
    lexicon.add_pattern_with_purpose("hab_sg3_usedto_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // WOULD (habitual past)
    // "We would walk to school", "He would always complain"
    // =========================================================

    lexicon.add_pattern_with_purpose("hab_subj_would_verb_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("hab_sg3_would_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // BE ABOUT TO + VERB (imminent future)
    // "I am about to leave", "She is about to start"
    // (about = Preposition, to = Preposition)
    // =========================================================

    lexicon.add_pattern_with_purpose("fut_subj_be_about_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Preposition),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("fut_sg3_be_about_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Preposition),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // PRESENT PROGRESSIVE AS FUTURE
    // "I am leaving tomorrow", "She is arriving soon"
    // =========================================================

    lexicon.add_pattern_with_purpose("fut_subj_be_verbing_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("fut_sg3_be_verbing_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Adverb),
    ], s);
}
