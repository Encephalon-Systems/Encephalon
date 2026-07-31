// src/math/arithmetic.rs - Basic arithmetic expressions

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn add_arithmetic_patterns(lexicon: &mut Lexicon) {
    // "2 plus 2 equals 4"
    lexicon.add_pattern_with_purpose(
        "arithmetic_addition",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::Conjunction), // plus, and
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),      // equals, is
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "5 minus 3 is 2"
    lexicon.add_pattern_with_purpose(
        "arithmetic_subtraction",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::Preposition), // minus, take away
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),      // is, equals
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "4 times 3 equals 12"
    lexicon.add_pattern_with_purpose(
        "arithmetic_multiplication",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),      // times
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),      // equals, is
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "10 divided by 2 is 5"
    lexicon.add_pattern_with_purpose(
        "arithmetic_division",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbPast),    // divided
            Slot::req(WordType::Preposition), // by
            Slot::req(WordType::Number),
            Slot::req(WordType::VerbSg),      // is, equals
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Sentence,
    );

    // "What is 5 plus 3?" (question form)
    lexicon.add_pattern_with_purpose(
        "q_arithmetic",
        vec![
            Slot::req(WordType::QuestionWord), // What
            Slot::req(WordType::VerbSg),       // is
            Slot::req(WordType::Number),
            Slot::req(WordType::Conjunction),  // plus, minus, times
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Question,
    );
}