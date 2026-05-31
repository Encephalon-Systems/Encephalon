// src/lib.rs - Library entry point with licensing information

//! # Lexicon Grammaticae
//!
//! A comprehensive natural language grammar validation and parsing library for Rust.

pub mod lexicon;
pub mod patterns;
pub mod utils;
pub mod decisions;
pub mod validator;

// Re-export commonly used items for convenience
pub use lexicon::Lexicon;
pub use lexicon::WordType;
pub use patterns::init_patterns;
pub use utils::split_words;
pub use decisions::DecisionEngine;
pub use validator::{Validator, ValidationResult, ValidationDetails};

// Re-export multi_def_speech functionality
pub use lexicon::multi_def_speech::{
    MultiDefWord, SemanticField, Register,
    get_feature_vector, get_enriched_entry, 
    is_multi_def, get_possible_types, export_for_ml
};