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

/// One exchange, as it will be replayed into the model's prompt next session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub user: String,
    pub assistant: String,
}

/// What TinyLlama remembers between runs.
///
/// The model itself is stateless — every reply is a fresh forward pass over a
/// prompt — so "memory" here means the transcript that gets replayed into that
/// prompt. Without it the model forgets your name the moment you stop typing,
/// which is exactly what a real session showed.
///
/// Postcard, like everything else this crate persists. Bounded on write rather
/// than on read: an unbounded transcript would eventually not fit the context
/// window, and silently truncating at prompt-build time would make the
/// forgetting look like a model failure instead of a storage decision.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Conversation {
    pub turns: Vec<Turn>,
}

/// How many exchanges to keep. Old turns fall off the front.
pub const MEMORY_LIMIT: usize = 40;

impl Conversation {
    pub fn remember(&mut self, user: &str, assistant: &str) {
        self.turns.push(Turn { user: user.to_string(), assistant: assistant.to_string() });
        if self.turns.len() > MEMORY_LIMIT {
            let excess = self.turns.len() - MEMORY_LIMIT;
            self.turns.drain(..excess);
        }
    }

    /// The most recent `n` exchanges, oldest first — the shape the prompt
    /// builder wants.
    pub fn recent(&self, n: usize) -> Vec<(String, String)> {
        self.turns
            .iter()
            .rev()
            .take(n)
            .rev()
            .map(|t| (t.user.clone(), t.assistant.clone()))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.turns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }
}

/// Write a conversation to `path` in Postcard.
pub fn save_conversation(c: &Conversation, path: &Path) -> Result<(), StoreError> {
    let bytes = postcard::to_allocvec(c).map_err(|e| StoreError::Codec(e.to_string()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(())
}

/// Read one back. A MISSING file is an empty conversation, not an error — a
/// first run has nothing to remember and should not look like a failure.
/// A CORRUPT file is still an error, because silently discarding a transcript
/// the user believes is saved is worse than saying so.
pub fn load_conversation(path: &Path) -> Result<Conversation, StoreError> {
    if !path.exists() {
        return Ok(Conversation::default());
    }
    let bytes = std::fs::read(path)?;
    postcard::from_bytes(&bytes).map_err(|e| StoreError::Codec(e.to_string()))
}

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
    fn a_conversation_round_trips_and_is_bounded() {
        let mut c = Conversation::default();
        for i in 0..(MEMORY_LIMIT + 5) {
            c.remember(&format!("q{i}"), &format!("a{i}"));
        }
        assert_eq!(c.len(), MEMORY_LIMIT, "old turns must fall off the front");
        assert_eq!(c.turns[0].user, "q5", "the OLDEST turns are the ones dropped");

        let dir = std::env::temp_dir().join("lexi_bert_convo_test");
        let path = dir.join("memory.postcard");
        save_conversation(&c, &path).expect("save");
        assert_eq!(load_conversation(&path).expect("load"), c);

        // recent() is oldest-first, which is the order a prompt needs.
        let r = c.recent(3);
        assert_eq!(r.len(), 3);
        assert!(r[0].0 < r[2].0, "recent() must return oldest-first: {r:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_first_run_has_an_empty_memory_not_an_error() {
        let missing = std::path::Path::new("/nonexistent/lexi_bert/memory.postcard");
        assert_eq!(
            load_conversation(missing).expect("a missing memory is empty, not a failure"),
            Conversation::default()
        );
    }

    #[test]
    fn a_missing_file_is_an_error_not_a_default() {
        let missing = std::path::Path::new("/nonexistent/lexi_bert/run.postcard");
        assert!(load(missing).is_err(), "a missing run must not read as an empty one");
    }
}
