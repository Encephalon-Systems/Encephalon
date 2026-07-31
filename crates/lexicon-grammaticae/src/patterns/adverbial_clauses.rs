// patterns/adverbial_clauses.rs - Adverbial clause patterns
// These are COMPLETE SENTENCES with adverbial clauses

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // TIME CLAUSES (when, while, as, before, after, until, since)
    // =====================================================
    
    // When + clause + main clause
    lexicon.add_pattern_with_purpose("adv_when_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // While + clause + main clause
    lexicon.add_pattern_with_purpose("adv_while_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Before + clause + main clause
    lexicon.add_pattern_with_purpose("adv_before_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // After + clause + main clause
    lexicon.add_pattern_with_purpose("adv_after_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Until + clause + main clause
    lexicon.add_pattern_with_purpose("adv_until_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Since + clause + main clause
    lexicon.add_pattern_with_purpose("adv_since_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // As soon as + clause + main clause
    lexicon.add_pattern_with_purpose("adv_as_soon_as_sentence", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // REASON CLAUSES (because, since, as)
    // =====================================================
    
    // Because + clause + main clause
    lexicon.add_pattern_with_purpose("adv_because_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Since (reason) + clause + main clause
    lexicon.add_pattern_with_purpose("adv_since_reason_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // As (reason) + clause + main clause
    lexicon.add_pattern_with_purpose("adv_as_reason_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // =====================================================
    // PURPOSE CLAUSES (so that, in order that)
    // =====================================================
    
    // So that + clause + main clause
    lexicon.add_pattern_with_purpose("adv_so_that_sentence", vec![
        r(WordType::Conjunction), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // In order that + clause + main clause
    lexicon.add_pattern_with_purpose("adv_in_order_that_sentence", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // CONCESSION CLAUSES (although, even though, though)
    // =====================================================
    
    // Although + clause + main clause
    lexicon.add_pattern_with_purpose("adv_although_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Even though + clause + main clause
    lexicon.add_pattern_with_purpose("adv_even_though_sentence", vec![
        r(WordType::Adverb), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Though + clause + main clause
    lexicon.add_pattern_with_purpose("adv_though_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // =====================================================
    // CONTRAST CLAUSES (whereas, while)
    // =====================================================
    
    // Whereas + clause + main clause
    lexicon.add_pattern_with_purpose("adv_whereas_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // While (contrast) + clause + main clause
    lexicon.add_pattern_with_purpose("adv_while_contrast_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // CONDITION CLAUSES (if, unless, provided that, as long as)
    // =====================================================
    
    // If + clause + main clause
    lexicon.add_pattern_with_purpose("adv_if_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Unless + clause + main clause
    lexicon.add_pattern_with_purpose("adv_unless_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Provided that + clause + main clause
    lexicon.add_pattern_with_purpose("adv_provided_that_sentence", vec![
        r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // As long as + clause + main clause
    lexicon.add_pattern_with_purpose("adv_as_long_as_sentence", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence);
}