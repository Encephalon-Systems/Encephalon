// patterns/imperative.rs - Command patterns
// ALL imperative patterns are FRAGMENTS (no subject)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // BASIC IMPERATIVE (verb only)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_verb", vec![
        r(WordType::VerbPl)
    ], purpose.clone());
    
    // =====================================================
    // IMPERATIVE WITH OBJECT
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_verb_noun", vec![
        r(WordType::VerbPl), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // IMPERATIVE WITH PRONOUN OBJECT
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_verb_pronoun", vec![
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], purpose.clone());

    // Ditransitive imperative: "Tell me the truth." / "Give him a book."
    lexicon.add_pattern_with_purpose("imperative_verb_pronoun_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());

    // =====================================================
    // IMPERATIVE WITH PREPOSITIONAL PHRASE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_verb_prep_noun", vec![
        r(WordType::VerbPl), r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // NEGATIVE IMPERATIVE (Don't...)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_neg_dont_verb", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("imperative_neg_dont_verb_noun", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // LET'S IMPERATIVE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_lets_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("imperative_lets_verb_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // PLEASE + IMPERATIVE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("imperative_please_verb", vec![
        r(WordType::Adverb), r(WordType::VerbPl)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("imperative_please_verb_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
}