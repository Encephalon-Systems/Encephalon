// src/lib.rs - Library entry point

pub mod lexicon;
pub mod patterns;
pub mod utils;

// Re-export commonly used items
pub use lexicon::Lexicon;
pub use lexicon::WordType;
pub use patterns::init_patterns;