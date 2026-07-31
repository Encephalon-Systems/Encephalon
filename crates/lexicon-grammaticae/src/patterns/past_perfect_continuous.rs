// patterns/past_perfect_continuous.rs - Past perfect continuous

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // PAST PERFECT CONTINUOUS (had been + verb-ing)
    // =====================================================
    
    // I had been waiting
    lexicon.add_pattern_with_purpose("past_perf_cont_pronoun_had_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Preposition), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She had been working
    lexicon.add_pattern_with_purpose("past_perf_cont_sg3_had_been_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Preposition), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // The team had been practicing
    lexicon.add_pattern_with_purpose("past_perf_cont_noun_had_been_ing", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), 
        r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Preposition), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // They had been studying all night
    lexicon.add_pattern_with_purpose("past_perf_cont_with_object", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb), o(WordType::NounSg)
    ], sentence.clone());
    
    // Past perfect continuous with duration (for two hours)
    lexicon.add_pattern_with_purpose("past_perf_cont_for_duration", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Number), r(WordType::NounPl)
    ], sentence.clone());
    
    // Past perfect continuous with "since"
    lexicon.add_pattern_with_purpose("past_perf_cont_since_time", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Past perfect continuous negative
    lexicon.add_pattern_with_purpose("past_perf_cont_neg_had_not_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // She hadn't been feeling well
    lexicon.add_pattern_with_purpose("past_perf_cont_neg_contraction", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::VerbIng), r(WordType::Adverb)
    ], sentence.clone());
    
    // Past perfect continuous in conditional sentences
    lexicon.add_pattern_with_purpose("past_perf_cont_conditional", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary),
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Past perfect continuous with "before"
    lexicon.add_pattern_with_purpose("past_perf_cont_before_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence);
}