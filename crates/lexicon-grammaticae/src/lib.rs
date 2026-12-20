//! # Lexicon Grammaticae — the grammar engine
//!
//! A rule-based English grammar engine: a hand-built lexicon, ~127k slot
//! patterns, a resolver (POS tagger) and a validator. No ML on the main path —
//! the Burn nets under `ml/` and `textgen/` are quarantined behind the `ml`
//! feature and are sealed, read-only observers.
//!
//! This crate is deliberately free of anything conversational. Memory, the
//! concept graph, reasoning, planning and the answer/response layer live in the
//! sibling `lexi` crate, which depends on this one. The edge runs one way, so
//! the engine stays usable as a plain grammar library.

pub mod decisions;
pub mod function_words;
pub mod lexicon;
pub mod math;
pub mod patterns;
pub mod roles;
pub mod rephrase;
/// The engine as a writer: a sentence from a description of what to say.
pub mod speak;
pub mod paraphrase;

/// A small query language over the lexicon, the pattern catalogue and the
/// taxonomy — see [`query::Query`].
pub mod query;

pub mod utils;
pub mod validator;

/// Terminal front-end for validation output — the presentation layer behind the
/// `lg` shell. Kept beside the validator it renders so the two are edited
/// together, but gated with the shell: it pulls in the terminal/audio stack
/// that a library consumer of the engine has no use for.
#[cfg(feature = "shell")]
pub mod validator_cli;

/// The Markdown corpus reader, gated out of the default build. Pure std; the
/// flag exists so `cargo build`/`cargo test` never compile it unless asked.
#[cfg(feature = "markdown")]
pub mod markdown;

// Re-export commonly used items for convenience
pub use lexicon::Lexicon;
pub use lexicon::WordType;
pub use lexicon::LexicalEntry;
pub use lexicon::thesaurus;
pub use patterns::init_patterns;
pub use query::{query, Answer, Domain, Query};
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