// patterns/coordinated_structures.rs - Coordinated structures (both...and, either...or, etc.)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // BOTH...AND (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("coord_both_noun_and_noun_verb_pl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("coord_both_adj_and_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("coord_both_verb_and_verb", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // EITHER...OR (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("coord_either_noun_or_noun_sg_verb", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("coord_either_verb_or_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Conjunction), r(WordType::VerbPl),
        r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // NEITHER...NOR (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("coord_neither_noun_nor_noun_sg_verb", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("coord_neither_noun_nor_noun_pl_verb", vec![
        r(WordType::Conjunction), r(WordType::NounPl), r(WordType::Conjunction), r(WordType::NounPl),
        r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // NOT ONLY...BUT ALSO (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("coord_not_only_noun_but_also_noun", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::NounSg),
        r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("coord_not_only_verb_but_also_verb", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // WHETHER...OR (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("coord_whether_verb_or_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // COORDINATED FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("coord_frag_noun_and_noun", vec![
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("coord_frag_adj_and_adj", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("coord_frag_verb_and_verb", vec![
        r(WordType::VerbIng), r(WordType::Conjunction), r(WordType::VerbIng)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("coord_frag_prep_and_prep", vec![
        r(WordType::Preposition), r(WordType::Conjunction), r(WordType::Preposition)
    ], fragment.clone());
}