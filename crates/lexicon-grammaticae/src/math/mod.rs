// src/math/mod.rs - Mathematical expressions and measurements

mod measurement;
mod arithmetic;
mod comparison;
mod currency;
mod fractions;
mod time_duration;
mod calculus;
mod arith_lang;
pub mod units;
pub mod calc;

pub use arith_lang::{
    arithmetic_expression, check_arithmetic_truth, is_arithmetic_statement, normalize_arithmetic,
    tokenize_arithmetic, ArithTruth,
};

pub use measurement::add_measurement_patterns;
pub use arithmetic::add_arithmetic_patterns;
pub use comparison::add_comparison_patterns;
pub use currency::add_currency_patterns;
pub use fractions::add_fraction_patterns;      // Fixed: add_fraction_patterns
pub use time_duration::add_time_duration_patterns;  // Fixed: add_time_duration_patterns
pub use calculus::add_calculus_patterns;

use crate::lexicon::Lexicon;

pub fn load_math_patterns(lexicon: &mut Lexicon) {
    println!("   Loading math patterns...");
    
    add_measurement_patterns(lexicon);
    add_arithmetic_patterns(lexicon);
    add_comparison_patterns(lexicon);
    add_currency_patterns(lexicon);
    add_fraction_patterns(lexicon);
    add_time_duration_patterns(lexicon);
    add_calculus_patterns(lexicon);
    units::load_units(lexicon);

    println!("✓ Math patterns loaded");
}