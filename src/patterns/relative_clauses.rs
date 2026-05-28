// patterns/relative_clauses.rs - Relative clause patterns
// FIXED: Only complete sentences with relative clauses

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPLETE SENTENCES WITH RELATIVE CLAUSES
    // =====================================================
    
    // "The cat that is sleeping is tired"
    lexicon.add_pattern_with_purpose("rel_complete_singular", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // "The cats that are sleeping are tired"
    lexicon.add_pattern_with_purpose("rel_complete_plural", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // "The two cats that are sleeping are tired"
    lexicon.add_pattern_with_purpose("rel_complete_num_plural", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // Non-defining relative clause (e.g., "John, who is my brother, lives here")
    lexicon.add_pattern_with_purpose("rel_non_defining_who", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbBe),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl), o(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    // Relative clause with preposition fronting (e.g., "the man to whom I spoke")
    lexicon.add_pattern_with_purpose("rel_prep_fronted_whom", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // Reduced relative clause (e.g., "the man sitting on the bench")
    lexicon.add_pattern_with_purpose("rel_reduced_ing_prep_full", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Fragment relative clauses (noun phrases only)
    // =====================================================
}