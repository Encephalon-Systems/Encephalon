// patterns/future_perfect.rs - Future perfect and future perfect continuous

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // FUTURE PERFECT (will have + past participle)
    // =====================================================
    
    // I will have finished
    lexicon.add_pattern_with_purpose("fut_perf_pronoun_will_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She will have arrived
    lexicon.add_pattern_with_purpose("fut_perf_sg3_will_have_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // The train will have left
    lexicon.add_pattern_with_purpose("fut_perf_noun_will_have_pastpart", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::Auxiliary), 
        r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // They will have eaten dinner
    lexicon.add_pattern_with_purpose("fut_perf_with_object", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::NounSg)
    ], sentence.clone());
    
    // Future perfect with time expression (by tomorrow)
    lexicon.add_pattern_with_purpose("fut_perf_by_time", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Future perfect with "by the time"
    lexicon.add_pattern_with_purpose("fut_perf_by_the_time", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction)
    ], sentence.clone());
    
    // Future perfect negative (won't have)
    lexicon.add_pattern_with_purpose("fut_perf_neg_wont_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), 
        r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She won't have finished by then
    lexicon.add_pattern_with_purpose("fut_perf_neg_with_time", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Adverb)
    ], sentence.clone());
    
    // =====================================================
    // FUTURE PERFECT CONTINUOUS (will have been + verb-ing)
    // =====================================================
    
    // I will have been waiting
    lexicon.add_pattern_with_purpose("fut_perf_cont_pronoun_will_have_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), 
        r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Preposition), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She will have been working
    lexicon.add_pattern_with_purpose("fut_perf_cont_sg3_will_have_been_ing", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), 
        r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Preposition), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Future perfect continuous with duration (for two hours)
    lexicon.add_pattern_with_purpose("fut_perf_cont_for_duration", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), 
        r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Number), r(WordType::NounPl)
    ], sentence.clone());
    
    // By next month, I will have been living here
    lexicon.add_pattern_with_purpose("fut_perf_cont_by_time_duration", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast), r(WordType::VerbIng), r(WordType::Adverb)
    ], sentence.clone());
    
    // Future perfect continuous negative
    lexicon.add_pattern_with_purpose("fut_perf_cont_neg_wont_have_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // They won't have been waiting long
    lexicon.add_pattern_with_purpose("fut_perf_cont_neg_duration", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Adverb)
    ], sentence);
}