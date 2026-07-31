// src/math/time_duration.rs - Time duration patterns

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn add_time_duration_patterns(lexicon: &mut Lexicon) {
    // Simple duration: "2 hours"
    lexicon.add_pattern_with_purpose(
        "duration_simple",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),
        ],
        PatternPurpose::Fragment,
    );

    // Duration ago: "3 days ago"
    lexicon.add_pattern_with_purpose(
        "duration_ago",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),
            Slot::req(WordType::Adverb),
        ],
        PatternPurpose::Fragment,
    );

    // "How long" question
    lexicon.add_pattern_with_purpose(
        "q_how_long",
        vec![
            Slot::req(WordType::QuestionWord),
            Slot::req(WordType::Adjective),
            Slot::req(WordType::VerbPast),
            Slot::req(WordType::PronounSubj),
            Slot::req(WordType::VerbBase),
        ],
        PatternPurpose::Question,
    );
}