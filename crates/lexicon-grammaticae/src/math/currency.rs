// src/math/currency.rs - Currency expressions

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn add_currency_patterns(lexicon: &mut Lexicon) {
    // "$100"
    lexicon.add_pattern_with_purpose(
        "currency_symbol_amount",
        vec![
            Slot::req(WordType::NounSg),      // $, £, €
            Slot::req(WordType::Number),
        ],
        PatternPurpose::Fragment,
    );

    // "100 dollars"
    lexicon.add_pattern_with_purpose(
        "currency_amount_unit",
        vec![
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),      // dollars, pounds, euros
        ],
        PatternPurpose::Fragment,
    );

    // "The book costs 20 dollars"
    lexicon.add_pattern_with_purpose(
        "currency_cost",
        vec![
            Slot::req(WordType::Determiner),  // The
            Slot::req(WordType::NounSg),      // book, item, product
            Slot::req(WordType::VerbSg),      // costs, is
            Slot::req(WordType::Number),
            Slot::req(WordType::NounPl),      // dollars, pounds
        ],
        PatternPurpose::Sentence,
    );

    // "How much does it cost?"
    lexicon.add_pattern_with_purpose(
        "q_how_much_cost",
        vec![
            Slot::req(WordType::QuestionWord), // How
            Slot::req(WordType::Determiner),   // much
            Slot::req(WordType::VerbSg),       // does
            Slot::req(WordType::PronounSubj),  // it
            Slot::req(WordType::VerbBase),     // cost
        ],
        PatternPurpose::Question,
    );
}