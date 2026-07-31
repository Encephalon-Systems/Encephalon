// Integration test for the algebra/calculus grammar patterns added in
// src/math/calculus.rs. These are spoken-math sentences the engine should
// validate. Run with:  cargo test --test calculus_grammar -- --nocapture

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon_grammaticae::math::load_math_patterns(&mut lexicon);
    lexicon
}

/// Spoken-math sentences the calculus patterns should accept.
const VALID: &[&str] = &[
    "the derivative of x is y",
    "the derivative of x equals y",
    "the derivative of x squared equals y",
    "the integral of x is y",
    "the integral of x equals y",
    "the limit of f as x approaches zero",
    "what is the derivative of x",
    "differentiate x",
    "integrate the function",
];

#[test]
fn calculus_sentences_validate() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut failures = Vec::new();
    for &s in VALID {
        if !v.is_valid(s) {
            failures.push(s);
        }
    }

    if !failures.is_empty() {
        panic!(
            "{} calculus sentence(s) failed to validate:\n  {}",
            failures.len(),
            failures.join("\n  ")
        );
    }
}
