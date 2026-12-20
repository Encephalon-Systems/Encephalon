//! # Lexi — the agent
//!
//! The conversational layer built on top of the [`lexicon_grammaticae`] grammar
//! engine. Everything here is about knowing, remembering and replying; nothing
//! here is about grammar, which is the engine's job.
//!
//! The stack, bottom up:
//!
//! - [`memory`] — the persistent long-term store (read at start-up, written on
//!   exit), so what Lexi is told in one session survives into the next.
//! - [`concepts`] — makes the engine's WordNet-style taxonomy walkable and folds
//!   in learned facts.
//! - [`reasoning`] — draws conclusions over that graph and **always carries the
//!   derivation**. Verdicts are three-valued; a No must be EARNED.
//! - [`planning`] — goal/step structure over the same knowledge.
//! - [`science`] — a factual knowledge base (particle ontology, the periodic
//!   table) that the answer layer surfaces via `:particle` / `:element`.
//! - [`ethics`] — the conduct layer.
//! - [`answer`] — Lexi's rule-based conversational AI, which reaches all of the
//!   above through `reply_with_mind` → `answer::thinking`, so new reasoning
//!   shows up in the REPL with no extra wiring.
//!
//! The binary is `src/main.rs` — Lexi's conversational REPL, which persists its
//! store across runs (`cargo run -p lexi`, or `make chat`). The grammar
//! validation shell is a separate binary, `lg`, in the engine crate.

pub mod answer;
// Keep existing Lexi callers source-compatible.
pub use lexicon_logos::{concepts, planning, reasoning};
pub mod ethics;
pub mod memory;
pub mod science;

/// A RON-backed tokenizer — the data of a HuggingFace tokenizer, without the
/// ML toolchain. `lexi_test` converts; this side only reads. See the module
/// docs for what is exact and what is approximate.
pub mod tokenizer;

// Re-export the engine under a stable path so downstream code (and the REPL)
// can reach grammar types without naming the dependency separately.
pub use lexicon_grammaticae as grammar;

pub use answer::{Context, Mind};
pub use concepts::ConceptGraph;
pub use memory::{Fact, LongTermMemory, Relation};

/// Crate version, surfaced in the REPL banner.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(feature = "lingua")]
pub mod lingua;

/// Sermo, the conversational model replacing Lingua. Plain Rust with no ML
/// dependency; it reads its weights from experiments/sermo/sermo.bin.
pub mod sermo;
