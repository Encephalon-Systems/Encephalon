// src/lib.rs - Library entry point with licensing information

//! # Lexicon Grammaticae
//!
//! A comprehensive natural language grammar validation and parsing library for Rust.

pub mod lexicon;
pub mod patterns;
pub mod utils;
pub mod decisions;

// Re-export commonly used items for convenience
pub use lexicon::Lexicon;
pub use lexicon::WordType;
pub use patterns::init_patterns;
pub use utils::split_words;
pub use decisions::DecisionEngine;  // ADD THIS LINE