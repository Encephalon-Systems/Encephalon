// src/math/fractions.rs - Fraction patterns

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn add_fraction_patterns(lexicon: &mut Lexicon) {
    // Simple fractions: "half", "quarter"
    lexicon.add_pattern_with_purpose(
        "fraction_simple",
        vec![
            Slot::req(WordType::NounSg),
        ],
        PatternPurpose::Fragment,
    );

    // Plural fractions: "two thirds", "three quarters"
    lexicon.add_pattern_with_purpose(
        "fraction_plural",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),
        ],
        PatternPurpose::Fragment,
    );

    // Fraction of something: "half of the cake"
    lexicon.add_pattern_with_purpose(
        "fraction_of",
        vec![
            Slot::req(WordType::NounSg),
            Slot::req(WordType::Preposition),
            Slot::req(WordType::Determiner),
            Slot::req(WordType::NounSg),
        ],
        PatternPurpose::Fragment,
    );
}