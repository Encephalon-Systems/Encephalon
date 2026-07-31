// patterns/quantity.rs - Quantity determiner patterns
// FIXED: "each/every" require singular nouns and verbs
// FIXED: "several/many/few/all/most/some" require plural nouns and verbs
// FIXED: Quantifier phrases without verbs are FRAGMENTS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let fragment = PatternPurpose::Fragment;
    
    // =====================================================
    // SINGULAR QUANTIFIERS (each, every) - SINGULAR VERBS
    // =====================================================
    
    // "Each cat sleeps"
    lexicon.add_pattern_with_purpose("quantity_each_noun_sg_verb_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], sentence.clone());
    
    // "Each cat is sleeping"
    lexicon.add_pattern_with_purpose("quantity_each_noun_sg_be_ing", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbIng)
    ], sentence.clone());
    
    // "Each cat is happy"
    lexicon.add_pattern_with_purpose("quantity_each_noun_sg_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // "Every cat sleeps"
    lexicon.add_pattern_with_purpose("quantity_every_noun_sg_verb_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], sentence.clone());
    
    // "Every cat is happy"
    lexicon.add_pattern_with_purpose("quantity_every_noun_sg_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // PLURAL QUANTIFIERS (all, most, many, several, few, some) - PLURAL VERBS
    // =====================================================
    
    // "All cats sleep"
    lexicon.add_pattern_with_purpose("quantity_all_noun_pl_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "All cats are sleeping"
    lexicon.add_pattern_with_purpose("quantity_all_noun_pl_be_ing", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng)
    ], sentence.clone());
    
    // "All cats are happy"
    lexicon.add_pattern_with_purpose("quantity_all_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // "Most cats sleep"
    lexicon.add_pattern_with_purpose("quantity_most_noun_pl_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "Most cats are happy"
    lexicon.add_pattern_with_purpose("quantity_most_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // "Many cats sleep"
    lexicon.add_pattern_with_purpose("quantity_many_noun_pl_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "Many cats are happy"
    lexicon.add_pattern_with_purpose("quantity_many_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // "Several cats sleep"
    lexicon.add_pattern_with_purpose("quantity_several_noun_pl_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "Several cats are happy"
    lexicon.add_pattern_with_purpose("quantity_several_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // "Few cats sleep"
    lexicon.add_pattern_with_purpose("quantity_few_noun_pl_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "Few cats are happy"
    lexicon.add_pattern_with_purpose("quantity_few_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // "Some cats sleep"
    lexicon.add_pattern_with_purpose("quantity_some_noun_pl_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "Some cats are happy"
    lexicon.add_pattern_with_purpose("quantity_some_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // QUANTIFIER PHRASES WITHOUT NOUNS - FRAGMENTS
    // (e.g., "All are happy" - requires context, handle as fragment)
    // =====================================================
    
    // "All are happy" - FRAGMENT (pronoun reference needed)
    lexicon.add_pattern_with_purpose("quantity_all_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ], fragment.clone());
    
    // "Most are happy" - FRAGMENT
    lexicon.add_pattern_with_purpose("quantity_most_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ], fragment.clone());
    
    // "Many are happy" - FRAGMENT
    lexicon.add_pattern_with_purpose("quantity_many_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ], fragment.clone());
    
    // "Several are happy" - FRAGMENT
    lexicon.add_pattern_with_purpose("quantity_several_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ], fragment.clone());
    
    // "Few are happy" - FRAGMENT
    lexicon.add_pattern_with_purpose("quantity_few_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ], fragment.clone());
    
    // "Some are happy" - FRAGMENT
    lexicon.add_pattern_with_purpose("quantity_some_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ], fragment.clone());
    
    // =====================================================
    // QUANTIFIER + BE + NOUN (with plural verb)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("quantity_all_noun_pl_are_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::NounPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("quantity_most_noun_pl_are_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::NounPl)
    ], sentence.clone());
    
    // =====================================================
    // REMOVED: Patterns with quantifiers as subjects without nouns
    // REMOVED: "Several is" type patterns (incorrect agreement)
    // REMOVED: Quantity phrases without verbs
    // =====================================================
}