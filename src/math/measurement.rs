// src/math/measurement.rs - "x years old", "x meters tall" patterns

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn add_measurement_patterns(lexicon: &mut Lexicon) {
    // "5 years old"
    lexicon.add_pattern_with_purpose(
        "measurement_age",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),    // years, months, days
            Slot::req(WordType::Adjective), // old
        ],
        PatternPurpose::Sentence,
    );

    // "10 minutes late"
    lexicon.add_pattern_with_purpose(
        "measurement_late",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),    // minutes, hours, seconds
            Slot::req(WordType::Adjective), // late, early
        ],
        PatternPurpose::Sentence,
    );

    // "2 meters tall"
    lexicon.add_pattern_with_purpose(
        "measurement_height",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),    // meters, feet, inches
            Slot::req(WordType::Adjective), // tall, high, long, wide, deep
        ],
        PatternPurpose::Sentence,
    );

    // "100 dollars worth"
    lexicon.add_pattern_with_purpose(
        "measurement_worth",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),    // dollars, pounds, euros
            Slot::req(WordType::Adjective), // worth
        ],
        PatternPurpose::Sentence,
    );

    // "5 years younger than John"
    lexicon.add_pattern_with_purpose(
        "comparative_measurement",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),
            Slot::req(WordType::Adjective), // younger, older, taller, shorter
            Slot::req(WordType::Preposition), // than
            Slot::req(WordType::NounSg),     // name
        ],
        PatternPurpose::Sentence,
    );

    // "How old are you?"
    lexicon.add_pattern_with_purpose(
        "q_how_old",
        vec![
            Slot::req(WordType::QuestionWord), // How
            Slot::req(WordType::Adjective),    // old, tall, long
            Slot::req(WordType::VerbBe),       // are, is
            Slot::req(WordType::PronounSubj),  // you, he, she, it
        ],
        PatternPurpose::Question,
    );

    // "How tall is the building?"
    lexicon.add_pattern_with_purpose(
        "q_how_tall",
        vec![
            Slot::req(WordType::QuestionWord), // How
            Slot::req(WordType::Adjective),    // tall, long, wide, deep
            Slot::req(WordType::VerbBe),       // is, was
            Slot::req(WordType::Determiner),   // the
            Slot::req(WordType::NounSg),       // building, box, room
        ],
        PatternPurpose::Question,
    );

    // "How many years old are you?"
    lexicon.add_pattern_with_purpose(
        "q_how_many_years_old",
        vec![
            Slot::req(WordType::QuestionWord), // How
            Slot::req(WordType::Determiner),   // many
            Slot::req(WordType::NounPl),       // years, minutes, meters
            Slot::req(WordType::Adjective),    // old, tall, long
            Slot::req(WordType::VerbBe),       // are, is
            Slot::req(WordType::PronounSubj),  // you, he, she, it
        ],
        PatternPurpose::Question,
    );
}