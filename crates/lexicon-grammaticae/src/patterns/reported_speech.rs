// patterns/reported_speech.rs - Reported/indirect speech variations

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // REPORTED SPEECH WITH SAY
    // =====================================================
    
    // He said that he was tired
    lexicon.add_pattern_with_purpose("rep_said_that_pronoun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She said the movie was good
    lexicon.add_pattern_with_purpose("rep_said_that_noun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // They said they would come
    lexicon.add_pattern_with_purpose("rep_said_that_would", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // I said I had seen it
    lexicon.add_pattern_with_purpose("rep_said_that_had_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::PronounObj)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED SPEECH WITH TELL
    // =====================================================
    
    // He told me that he was happy
    lexicon.add_pattern_with_purpose("rep_told_obj_that_pronoun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She told us the news was good
    lexicon.add_pattern_with_purpose("rep_told_obj_that_noun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Adjective)
    ], sentence.clone());
    
    // They told me to wait
    lexicon.add_pattern_with_purpose("rep_told_obj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // The teacher told us to study
    lexicon.add_pattern_with_purpose("rep_told_obj_to_verb_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED QUESTIONS (indirect questions)
    // =====================================================
    
    // He asked if I was ready
    lexicon.add_pattern_with_purpose("rep_asked_if_pronoun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She asked where I lived
    lexicon.add_pattern_with_purpose("rep_asked_wh_pronoun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // They asked what time it was
    lexicon.add_pattern_with_purpose("rep_asked_what_time", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord), r(WordType::NounSg),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // I wondered why he left
    lexicon.add_pattern_with_purpose("rep_wondered_why", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::QuestionWord),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED COMMANDS
    // =====================================================
    
    // He ordered me to leave
    lexicon.add_pattern_with_purpose("rep_ordered_obj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // The general commanded them to attack
    lexicon.add_pattern_with_purpose("rep_commanded_obj_to_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // She told me not to go
    lexicon.add_pattern_with_purpose("rep_told_obj_not_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Adverb), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED SPEECH WITH ADVICE
    // =====================================================
    
    // He advised me to rest
    lexicon.add_pattern_with_purpose("rep_advised_obj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // She suggested that we leave
    lexicon.add_pattern_with_purpose("rep_suggested_that_pronoun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // The doctor recommended resting
    lexicon.add_pattern_with_purpose("rep_recommended_gerund", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED SPEECH WITH PROMISES
    // =====================================================
    
    // He promised to help
    lexicon.add_pattern_with_purpose("rep_promised_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // She promised that she would call
    lexicon.add_pattern_with_purpose("rep_promised_that_would", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED SPEECH WITH DENIALS
    // =====================================================
    
    // He denied stealing the money
    lexicon.add_pattern_with_purpose("rep_denied_gerund", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // She denied that she had done it
    lexicon.add_pattern_with_purpose("rep_denied_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::PronounObj)
    ], sentence);
}