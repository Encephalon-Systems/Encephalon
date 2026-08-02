//! Persistence, in Postcard.
//!
//! The engine's quarantined model recorders (`ml/`, `textgen/`, `convo/`)
//! already store their weights as Postcard rather than Burn's default bincode.
//! Experiment records use the same format rather than inventing a second one
//! for the same job — one format to read, one to debug, one to version.
//!
//! What is stored is a RUN: which model, against which sentences, with what
//! result. A benchmark you cannot re-read later is a benchmark you will rerun
//! and misremember.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::agreement::Agreement;
use crate::masked::MaskedTrial;

/// Everything one experiment produced.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// Which model was used — including whether it was the stub, since a run
    /// against the stub proves nothing about a language model.
    pub model: String,
    /// Free-text note: what was being asked.
    pub note: String,
    /// Model-vs-engine agreement, when that arm was run.
    pub agreement: Option<Agreement>,
    /// Masked-slot trials, when that arm was run.
    pub masked: Vec<MaskedTrial>,
}

#[derive(Debug)]
pub enum StoreError {
    Io(std::io::Error),
    Codec(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "{e}"),
            StoreError::Codec(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        StoreError::Io(e)
    }
}

/// Write a run to `path` in Postcard.
pub fn save(run: &Run, path: &Path) -> Result<(), StoreError> {
    let bytes = postcard::to_allocvec(run).map_err(|e| StoreError::Codec(e.to_string()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(())
}

/// Read a run back.
pub fn load(path: &Path) -> Result<Run, StoreError> {
    let bytes = std::fs::read(path)?;
    postcard::from_bytes(&bytes).map_err(|e| StoreError::Codec(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agreement::{Agreement, Disagreement};

    #[test]
    fn a_run_survives_a_round_trip() {
        let run = Run {
            model: "stub".into(),
            note: "smoke".into(),
            agreement: Some(Agreement {
                both_accept: 3,
                both_reject: 2,
                model_over_accepts: 1,
                model_over_rejects: 0,
                disagreements: vec![Disagreement {
                    sentence: "The dog eat the bone.".into(),
                    engine_valid: false,
                    model_valid: true,
                    model_score: 0.8,
                    engine_issues: vec!["subject-verb agreement".into()],
                }],
            }),
            masked: vec![],
        };
        let dir = std::env::temp_dir().join("lexi_bert_store_test");
        let path = dir.join("run.postcard");
        save(&run, &path).expect("save");
        let back = load(&path).expect("load");
        assert_eq!(run, back, "postcard round-trip must be lossless");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_is_an_error_not_a_default() {
        let missing = std::path::Path::new("/nonexistent/lexi_bert/run.postcard");
        assert!(load(missing).is_err(), "a missing run must not read as an empty one");
    }
}
