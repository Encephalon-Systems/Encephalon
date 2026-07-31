// src/math/comparison.rs - Comparative expressions

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn add_comparison_patterns(lexicon: &mut Lexicon) {
    // "5 is greater than 3"
    lexicon.add_pattern_with_purpose(
        "comparison_greater",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),      // is
            Slot::req(WordType::Adjective),   // greater, larger, bigger, more
            Slot::req(WordType::Preposition), // than
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "10 is less than 20"
    lexicon.add_pattern_with_purpose(
        "comparison_less",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),
            Slot::req(WordType::Adjective),   // less, smaller, fewer
            Slot::req(WordType::Preposition), // than
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "5 equals 5"
    lexicon.add_pattern_with_purpose(
        "comparison_equal",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),      // equals, is
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "Is 5 greater than 3?" (question)
    lexicon.add_pattern_with_purpose(
        "q_comparison",
        vec![
            Slot::req(WordType::VerbSg),      // Is, Are
            Slot::req(WordType::Number),
            Slot::req(WordType::Adjective),   // greater, less, equal
            Slot::opt(WordType::Preposition), // than (optional for equals)
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Question,
    );
}