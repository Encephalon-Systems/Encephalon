// patterns/errors/article.rs - Missing article warnings (priority 80)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // "Doctor works" → could be "The doctor works" (but might be name)
    // This is a warning, not a hard error (priority lower than valid patterns)
    lexicon.add_pattern_with_priority("warning_missing_article_subject", vec![
        r(WordType::NounSg), r(WordType::VerbSg)
    ], 80);
    
    // "Doctors works" → should be "Doctors work" (plural verb) or "The doctor works"
    lexicon.add_pattern_with_priority("warning_missing_article_plural_subject", vec![
        r(WordType::NounPl), r(WordType::VerbSg)
    ], 80);
    
    // "She hears teacher" → "She hears the teacher"
    lexicon.add_pattern_with_priority("warning_missing_article_object", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], 80);
    
    // "He likes dog" → "He likes the dog" or "He likes dogs"
    lexicon.add_pattern_with_priority("warning_missing_article_object_det", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], 80);
    
    // "I have cat" → "I have a cat"
    lexicon.add_pattern_with_priority("warning_missing_article_after_have", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], 80);

    // "She plays flower" → "She plays the flower" or "She plays a flower"
    lexicon.add_pattern_with_priority("warning_missing_article_after_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], 80);

    // "He eats apple" → "He eats an apple"
    lexicon.add_pattern_with_priority("warning_missing_article_after_transitive", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], 80);
}