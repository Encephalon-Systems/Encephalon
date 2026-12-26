//! Lexicon Enkyklios - a standalone structured knowledge library.
//!
//! Enkyklios owns Prolog discovery and loading. Applications provide a
//! knowledge directory at runtime; no domain or individual `.pl` file is
//! compiled into the Rust library.

mod error;
mod knowledge;
mod prolog;
mod safeguard;

pub use error::{Error, Result};
pub use knowledge::{
    holds_knowledge_pack, KnowledgeBase, NounFacts, PackInfo, PredicateSignature, SharedPredicate,
};
pub use prolog::{term_to_display, PrologEngine};
pub use scryer_prolog::{LeafAnswer, Term};

/// Initialize a knowledge base from a runtime-selected directory.
///
/// The directory must contain either `main.pl` or `load.pl`. The selected
/// entrypoint is responsible for loading the rest of its knowledge pack.
///
/// # Example
///
/// ```no_run
/// use lexicon_enkyklios::init;
///
/// let mut kb = init("knowledge").expect("failed to load knowledge");
/// let animals = kb.query_all("mammal(X).").expect("query failed");
/// println!("{animals:?}");
/// ```
pub fn init<P: AsRef<std::path::Path>>(path: P) -> Result<KnowledgeBase> {
    KnowledgeBase::from_directory(path)
}
