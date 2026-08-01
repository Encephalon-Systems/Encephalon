// Each consumer pulls this whole module in via `#[path]` and uses only part of
// it — the `lexi` binary wants inference, `examples/ml.rs` wants training —
// so dead_code fires on whichever half the current consumer does not call. The
// items are the module's API, not abandoned code, and deleting them to silence
// the lint would break the other consumer. Scoped to this module only.
#![allow(dead_code)]

// src/ml/ - Quarantined machine-learning module (Burn).
//
// ================================ QUARANTINE =================================
// This folder is a sealed, read-only observer of the grammar engine. It MUST
// NOT change how the engine behaves:
//
//   * It is NOT declared in src/lib.rs or src/main.rs. The library and binary
//     never see it and never link Burn. It is compiled only when the
//     `examples/ml_grammar.rs` trainer pulls it in via `#[path = ...]`.
//   * Burn is an OPTIONAL dependency behind the off-by-default `ml` feature, so
//     `cargo build` and `cargo test` do not compile any of this.
//   * It only READS from the public API (Validator verdicts + POS tags). It
//     never mutates the lexicon, patterns, validator, or any engine state.
//   * Its only output is its own learned weights, written to src/ml/model/.
//
// In short: the model learns *from* the engine but can never feed back into it.
// ============================================================================
//
// Task: a grammaticality classifier. It builds a labeled dataset by asking the
// existing `Validator` whether generated/corrupted sentences are grammatical,
// encodes each sentence as order-aware part-of-speech features, and trains a
// small Burn MLP to predict valid vs. invalid. Training runs automatically and
// reports loss/accuracy each epoch.

pub mod features;
pub mod data;
pub mod model;
pub mod postcard_recorder;
pub mod train;

/// Where the trained weights are written (PostcardFileRecorder appends `.postcard`).
///
/// Anchored to the owning crate via `CARGO_MANIFEST_DIR` rather than the process
/// working directory. Before the workspace split the crate root WAS the repo
/// root, so a bare "src/ml/model/grammar" happened to resolve; after it, the same
/// string would have pointed at a path that does not exist and the trainer would
/// have written its weights into thin air. The module still writes only its own
/// folder, which is what the quarantine actually promises.
pub const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/ml/model/grammar");
