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
}

/// Alias for `Result<T, Error>`.
pub type Result<T> = std::result::Result<T, Error>;