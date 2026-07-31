// patterns/conditional_expanded.rs - Additional conditional patterns
// All conditional patterns are FRAGMENTS (need main clause)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    
    // =====================================================
    // INVERSION IN CONDITIONALS (Had I known, Were he to come)
    // =====================================================
    
    // Had I known, I would have acted
    lexicon.add_pattern_with_purpose("cond_inv_had_subj_pastpart", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], fragment.clone());
    
    // Were she to arrive, we would start
    lexicon.add_pattern_with_purpose("cond_inv_were_subj_to_verb", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Should you need help, call me
    lexicon.add_pattern_with_purpose("cond_inv_should_subj_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], fragment.clone());
    
    // Had it not been for you, I would have failed
    lexicon.add_pattern_with_purpose("cond_inv_had_it_not_been_for", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], fragment.clone());
    
    // =====================================================
    // MIXED CONDITIONALS (past condition, present result)
    // =====================================================
    
    // If she had studied, she would be confident now
    lexicon.add_pattern_with_purpose("cond_mixed_past_present_extended", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Adverb)
    ], fragment.clone());
    
    // If I were rich, I would have bought that house
    lexicon.add_pattern_with_purpose("cond_mixed_present_past_extended", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH MODALS (would, could, might, should)
    // =====================================================
    
    // If you tried, you could succeed
    lexicon.add_pattern_with_purpose("cond_if_past_could", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // If we leave now, we might arrive early
    lexicon.add_pattern_with_purpose("cond_if_present_might", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ], fragment.clone());
    
    // If he calls, I should answer
    lexicon.add_pattern_with_purpose("cond_if_present_should", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH UNLESS, ONLY IF, EVEN IF (expanded)
    // =====================================================
    
    // Unless you study, you won't pass
    lexicon.add_pattern_with_purpose("cond_unless_wont", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Only if you apologize will I forgive you
    lexicon.add_pattern_with_purpose("cond_only_if_inversion", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], fragment.clone());
    
    // Even if it rains, we will go
    lexicon.add_pattern_with_purpose("cond_even_if_future", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH SUPPOSING/ASSUMING/GIVEN THAT
    // =====================================================
    
    // Supposing that it rains, what will you do?
    lexicon.add_pattern_with_purpose("cond_supposing_that", vec![
        r(WordType::VerbIng), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Assuming that he agrees, we can proceed
    lexicon.add_pattern_with_purpose("cond_assuming_that", vec![
        r(WordType::VerbIng), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Given that she is tired, she should rest
    lexicon.add_pattern_with_purpose("cond_given_that", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH PROVIDING/PROVIDED (expanded)
    // =====================================================
    
    // Providing that the weather improves, we'll go
    lexicon.add_pattern_with_purpose("cond_providing_that_extended", vec![
        r(WordType::VerbIng), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Provided that you pay, you can stay
    lexicon.add_pattern_with_purpose("cond_provided_that_extended", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH AS LONG AS (expanded)
    // =====================================================
    
    // As long as you're happy, I'm happy
    lexicon.add_pattern_with_purpose("cond_as_long_as_extended", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH IF SO / IF NOT (expanded)
    // =====================================================
    
    // If so, let me know
    lexicon.add_pattern_with_purpose("cond_if_so_imperative", vec![
        r(WordType::Conjunction), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ], fragment.clone());
    
    // If not, we'll try again
    lexicon.add_pattern_with_purpose("cond_if_not_future", vec![
        r(WordType::Conjunction), r(WordType::Adverb),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ], fragment.clone());
    
    // =====================================================
    // CONDITIONALS WITH IMAGINE/SUPPOSE (imperative conditionals)
    // =====================================================
    
    // Imagine you won the lottery, what would you do?
    lexicon.add_pattern_with_purpose("cond_imagine_imperative", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Suppose they offered you the job, would you accept?
    lexicon.add_pattern_with_purpose("cond_suppose_imperative", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment);
}