// src/math/calculus.rs - Grammar patterns (and supporting vocabulary) for
// algebra/calculus English, so the engine validates sentences like
// "the derivative of x squared is two x" as grammatical.
//
// This is the *language* side of the math feature; the actual computation lives
// in `crate::math::calc`.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};

pub fn add_calculus_patterns(lexicon: &mut Lexicon) {
    add_vocabulary(lexicon);

    // Slot sequences below mirror the *resolved* tags the engine assigns:
    // "is" -> VerbBe, "equals" -> VerbSg, "squared"/"cubed" -> VerbPast,
    // "as" -> Conjunction, "limit" -> VerbBase. Power words are optional so one
    // pattern covers several spoken shapes. (The engine's clause validator
    // rejects a bare Number as a verb complement, so right-hand sides here use
    // a noun phrase: "equals y", "equals y squared" — not "equals zero".)

    // "the derivative of x [squared] equals y [squared]"
    lexicon.add_pattern_with_purpose(
        "calc_derivative_equals",
        vec![
            Slot::req(WordType::Determiner),  // the
            Slot::req(WordType::NounSg),      // derivative / integral
            Slot::req(WordType::Preposition), // of
            Slot::req(WordType::NounSg),      // x / function
            Slot::opt(WordType::VerbPast),    // squared / cubed
            Slot::req(WordType::VerbSg),      // equals
            Slot::req(WordType::NounSg),      // x / expression
            Slot::opt(WordType::VerbPast),    // squared / cubed
        ],
        PatternPurpose::Sentence,
    );

    // "the derivative of x [squared] is y [squared]"  (copular "is")
    lexicon.add_pattern_with_purpose(
        "calc_derivative_is",
        vec![
            Slot::req(WordType::Determiner),
            Slot::req(WordType::NounSg),
            Slot::req(WordType::Preposition),
            Slot::req(WordType::NounSg),
            Slot::opt(WordType::VerbPast),
            Slot::req(WordType::VerbBe), // is
            Slot::req(WordType::NounSg),
            Slot::opt(WordType::VerbPast),
        ],
        PatternPurpose::Sentence,
    );

    // "the limit of f as x approaches zero"
    lexicon.add_pattern_with_purpose(
        "calc_limit_as_approaches",
        vec![
            Slot::req(WordType::Determiner),  // the
            Slot::req(WordType::NounSg),      // limit (verb-homograph after an
                                              // article re-tags as a noun)
            Slot::req(WordType::Preposition), // of
            Slot::req(WordType::NounSg),      // f / x
            Slot::req(WordType::Conjunction), // as
            Slot::req(WordType::NounSg),      // x
            Slot::req(WordType::VerbSg),      // approaches
            Slot::req(WordType::Number),      // zero
        ],
        PatternPurpose::Sentence,
    );

    // Imperative: "differentiate x [squared]" / "integrate the function"
    lexicon.add_pattern_with_purpose(
        "calc_imperative_op",
        vec![
            Slot::req(WordType::VerbBase),  // differentiate / integrate / solve / simplify
            Slot::opt(WordType::Determiner),
            Slot::req(WordType::NounSg),    // x / function
            Slot::opt(WordType::VerbPast),  // squared
        ],
        PatternPurpose::Sentence,
    );

    // Question: "what is the derivative of x [squared]?"
    lexicon.add_pattern_with_purpose(
        "q_calc_derivative",
        vec![
            Slot::req(WordType::QuestionWord), // what
            Slot::req(WordType::VerbBe),       // is
            Slot::req(WordType::Determiner),   // the
            Slot::req(WordType::NounSg),       // derivative / integral
            Slot::req(WordType::Preposition),  // of
            Slot::req(WordType::NounSg),       // x
            Slot::opt(WordType::VerbPast),     // squared
        ],
        PatternPurpose::Question,
    );
}

/// Register math vocabulary the patterns rely on. Words are only added if the
/// lexicon does not already know them, to avoid clobbering existing entries.
fn add_vocabulary(lexicon: &mut Lexicon) {
    // Nouns (concepts).
    for n in [
        "derivative",
        "integral",
        "antiderivative",
        "limit",
        "slope",
        "tangent",
        "function",
        "equation",
        "variable",
        "coefficient",
        "polynomial",
        "exponent",
        "calculus",
        "algebra",
        "expression",
        "infinity",
    ] {
        add_if_absent(lexicon, n, WordType::NounSg);
    }

    // Single-letter symbolic variables behave as nouns in spoken math.
    for v in ["x", "y", "z", "n", "t", "f", "g", "u"] {
        add_if_absent(lexicon, v, WordType::NounSg);
    }

    // Operation verbs (base + 3rd-person singular).
    for v in ["differentiate", "integrate", "factor", "expand"] {
        add_if_absent(lexicon, v, WordType::VerbBase);
    }
    for v in ["approaches", "converges", "diverges", "differentiates", "integrates"] {
        add_if_absent(lexicon, v, WordType::VerbSg);
    }

    // Adjectives describing powers / properties.
    for a in ["squared", "cubed", "continuous", "differentiable", "linear", "quadratic"] {
        add_if_absent(lexicon, a, WordType::Adjective);
    }
}

fn add_if_absent(lexicon: &mut Lexicon, word: &str, ty: WordType) {
    if lexicon.get_types(word).is_none() {
        lexicon.add_word(word, ty);
    }
}
