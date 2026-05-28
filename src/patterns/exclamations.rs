// patterns/exclamations.rs - Exclamation patterns
// FIXED: Exclamations are FRAGMENTS, not complete sentences

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let purpose = PatternPurpose::Fragment;
    
    // What + noun phrase
    lexicon.add_pattern_with_purpose("excl_what_np", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("excl_what_adj_np", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("excl_what_np_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl)
    ], purpose.clone());
    
    // How + adjective
    lexicon.add_pattern_with_purpose("excl_how_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], purpose.clone());
    
    // How + adjective + subject + verb (complete sentence - keep as Sentence)
    lexicon.add_pattern_with_purpose("excl_how_adj_subj_verb", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], PatternPurpose::Sentence);
    
    // How + adverb
    lexicon.add_pattern_with_purpose("excl_how_adv", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], purpose.clone());
    
    // Such + noun phrase
    lexicon.add_pattern_with_purpose("excl_such_np", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("excl_such_adj_np", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    // So + adjective
    lexicon.add_pattern_with_purpose("excl_so_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], purpose.clone());
    
    // So + adverb
    lexicon.add_pattern_with_purpose("excl_so_adv", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], purpose.clone());
    
    // Too + adjective
    lexicon.add_pattern_with_purpose("excl_too_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], purpose.clone());
}