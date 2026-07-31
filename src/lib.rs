// src/lib.rs - Library entry point with licensing information

//! # Lexicon Grammaticae
//!
//! A comprehensive natural language grammar validation and parsing library for Rust.

pub mod lexicon;
pub mod patterns;
pub mod utils;
pub mod decisions;
pub mod validator;
pub mod math;
pub mod science;
pub mod function_words;
pub mod answer;
pub mod ethics;
pub mod memory;

pub mod concepts;
pub mod reasoning;
pub mod planning;
// Re-export commonly used items for convenience
pub use lexicon::Lexicon;
pub use lexicon::WordType;
pub use lexicon::LexicalEntry;
pub use lexicon::thesaurus;
pub use patterns::init_patterns;
pub use utils::split_words;
pub use decisions::DecisionEngine;
pub use validator::{resolve_like_validator, Validator, ValidationResult, ValidationDetails};

// Re-export semantics module (now part of lexicon)
pub use lexicon::semantics::{
    SemanticAnalyzer, SemanticResult, WordAnalysis,
    SentimentAnalyzer, Sentiment,
    CoherenceChecker, CoherenceResult,
    SemanticField, get_semantic_field, are_compatible,
    WordMeaning, WordMeaningDB,
    WordNet,
};

// Re-export multi_def_speech functionality
pub use lexicon::multi_def_speech::{
    MultiDefWord, SemanticField as MultiDefSemanticField, Register,
    get_feature_vector, get_enriched_entry, 
    is_multi_def, get_possible_types, export_for_ml,
    get_synonyms, get_antonyms, get_senses, WordSense,
};

// Re-export unit-conversion utilities (metric <-> imperial)
pub use math::units::{convert, convert_to_other_system, Dimension, System, Unit};

// Re-export number utilities
pub use lexicon::numbers::{
    is_number, parse_number_value, is_singular_number, is_plural_number,
    cardinal_to_ordinal, is_fraction,
    arabic_to_roman, roman_to_arabic, is_roman_numeral,
};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Quick validation helper - returns true if the sentence is grammatically valid
pub fn is_grammatically_valid(lexicon: &Lexicon, sentence: &str) -> bool {
    let validator = Validator::new(lexicon);
    validator.is_valid(sentence)
}

/// Quick semantic analysis helper
pub fn analyze_semantics(lexicon: &Lexicon, sentence: &str) -> SemanticResult {
    let analyzer = SemanticAnalyzer::new(lexicon.clone());
    analyzer.analyze(sentence)
}

/// Get pattern count
pub fn pattern_count(lexicon: &Lexicon) -> usize {
    lexicon.patterns.len()
}

/// Get word count
pub fn word_count(lexicon: &Lexicon) -> usize {
    lexicon.word_count()
}