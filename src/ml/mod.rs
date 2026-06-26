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
pub const MODEL_PATH: &str = "src/ml/model/grammar";
