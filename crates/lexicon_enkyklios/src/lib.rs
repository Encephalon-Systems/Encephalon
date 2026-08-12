//! Lexicon Enkyklios - A standalone structured knowledge library
//!
//! This library provides access to a knowledge base of zoological facts
//! using an embedded Scryer Prolog `Machine` as the inference engine.

mod error;
mod knowledge;
mod prolog;

pub use error::{Error, Result};
pub use knowledge::KnowledgeBase;
pub use prolog::{term_to_display, PrologEngine};
pub use scryer_prolog::{LeafAnswer, Term};

/// Initializes the knowledge base with the zoology facts, using the
/// directory shipped inside this crate.
///
/// # Example
///
/// ```no_run
/// use lexicon_enkyklios::KnowledgeBase;
///
/// let mut kb = KnowledgeBase::from_directory(
///     concat!(env!("CARGO_MANIFEST_DIR"), "/knowledge/zoology")
/// ).expect("failed to load knowledge base");
///
/// for bindings in kb.query_all("mammal(X).").expect("query failed") {
///     println!("{:?}", bindings);
/// }
/// ```
pub fn init() -> Result<KnowledgeBase> {
    KnowledgeBase::from_directory(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/knowledge/zoology"
    ))
}