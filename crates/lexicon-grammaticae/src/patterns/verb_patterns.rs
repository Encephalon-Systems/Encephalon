// patterns/verb_patterns.rs - Complex verb patterns (verb + verb)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // VERB + GERUND (already have some, add more)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("verb_gerund_admit", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_gerund_deny", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_gerund_suggest", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_gerund_recommend", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbIng)
    ], sentence.clone());
    
    // =====================================================
    // VERB + INFINITIVE (already have some, add more)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("verb_infinitive_agree", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_infinitive_refuse", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_infinitive_offer", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_infinitive_manage", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // VERB + OBJECT + INFINITIVE (already have some, add more)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("verb_obj_infinitive_advise", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_obj_infinitive_convince", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_obj_infinitive_remind", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // VERB + OBJECT + BARE INFINITIVE (make, let, help)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("verb_obj_bare_infinitive_help", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // VERB + THAT-CLAUSE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("verb_that_clause_believe", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_that_clause_think", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("verb_that_clause_say", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
}