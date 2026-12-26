//! Error handling for the Lexicon Enkyklios library.

use std::path::PathBuf;
use thiserror::Error;

/// Main error type for the knowledge library.
#[derive(Error, Debug)]
pub enum Error {
    /// Failed to load a Prolog file.
    #[error("Failed to load Prolog file '{path}': {source}")]
    PrologLoad {
        path: PathBuf,
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    /// A query raised a Prolog exception, or the engine rejected it.
    #[error("Prolog query failed: {0}")]
    Query(String),

    /// Failed to find or read the knowledge base directory.
    #[error("Knowledge base directory not found: {0}")]
    KnowledgeDirNotFound(String),

    /// The query ran past its inference budget and was cut off.
    ///
    /// Deliberately an ERROR rather than a short result: a truncated
    /// enumeration looks exactly like a complete one, and a caller that reads
    /// "no more solutions" as "no such fact" would report a wrong answer with
    /// full confidence. Losing the query is the recoverable failure; quietly
    /// losing half of it is not.
    #[error("Prolog query exceeded its {limit}-inference budget: {query}")]
    Budget { query: String, limit: u64 },

    /// The text names something outside the knowledge (a shell, a process,
    /// a socket, a file write: `safeguard.rs`), so it was never run.
    #[error("Refused: {what} reaches outside the knowledge")]
    Refused { what: String },
}

/// Alias for `Result<T, Error>`.
pub type Result<T> = std::result::Result<T, Error>;