// patterns/comparative.rs - Comparative and superlative patterns
// FIXED: Only complete sentence patterns, fragments removed

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPARATIVE SENTENCES (Subject + be + adjective + than + noun)
    // =====================================================
    
    // Pronoun + be + comparative adjective + than + noun
    lexicon.add_pattern_with_purpose("comparative_pronoun_is_adj_than_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("comparative_pronoun_are_adj_than_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Determiner + noun + be + comparative adjective + than + noun
    lexicon.add_pattern_with_purpose("comparative_det_noun_sg_is_adj_than_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("comparative_det_noun_pl_are_adj_than_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // COMPARATIVE WITH VERB (runs faster than)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comparative_noun_verb_adv_than_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Adverb), r(WordType::Conjunction), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("comparative_pronoun_verb_adv_than_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // SUPERLATIVE SENTENCES (Subject + be + the + adjective + of/in)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("superlative_det_noun_sg_is_det_adj_prep_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Preposition),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("superlative_pronoun_is_det_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("superlative_pronoun_are_det_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // EQUATIVE SENTENCES (as...as)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("equative_det_noun_sg_is_as_adj_as_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("equative_pronoun_are_as_adj_as_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // IRREGULAR COMPARATIVES (better than, worse than)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("comparative_better_than", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("comparative_worse_than", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Fragment patterns (more and more, less and less, at least, at most)
    // These are phrases, not complete sentences
    // =====================================================
}