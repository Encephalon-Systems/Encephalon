// patterns/double_comparatives.rs - Double comparative patterns
// "more and more", "better and better", "less and less", "bigger and bigger"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::ValidFragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // DOUBLE COMPARATIVE FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("double_comp_more_and_more", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_less_and_less", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_adj_and_adj", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_better_and_better", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_worse_and_worse", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_farther_and_farther", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment.clone());
    
    // =====================================================
    // DOUBLE COMPARATIVE IN SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("double_comp_sg3_be_getting_adj_and_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_subj_be_getting_adv_and_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_subj_verb_more_and_more_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_noun_be_getting_adj_and_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::VerbIng), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_subj_grow_adj_and_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("double_comp_sg3_grows_adv_and_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::Adverb)
    ], sentence);
}