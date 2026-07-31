// patterns/comparatives_expanded.rs - Expanded comparative and superlative patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let fragment = PatternPurpose::Fragment;
    
    // =====================================================
    // COMPARATIVE WITH NOUN PHRASES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comp_more_noun_than_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("comp_less_noun_than_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // COMPARATIVE WITH VERB PHRASES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comp_verb_more_than_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Adverb),
        r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("comp_verb_less_than_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Adverb),
        r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // SUPERLATIVE WITH VERB PHRASES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("superl_verb_the_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounPl)
    ], sentence.clone());
    
    // =====================================================
    // PROPORTIONAL COMPARATIVES (the more... the more...)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comp_the_more_the_more", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("comp_the_adj_the_adj", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], sentence.clone());
    
    // =====================================================
    // COMPARATIVE FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comp_frag_more_than", vec![
        r(WordType::Adverb), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("comp_frag_less_than", vec![
        r(WordType::Adverb), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("comp_frag_as_as", vec![
        r(WordType::Adverb), r(WordType::Conjunction)
    ], fragment.clone());
    
    // =====================================================
    // IRREGULAR COMPARATIVES (better, worse, farther, further)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comp_better_than_ever", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adverb)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("comp_worse_than_ever", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adverb)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("comp_farther_than", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
}