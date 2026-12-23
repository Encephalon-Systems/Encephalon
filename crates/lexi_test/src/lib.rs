//! `lexi_test` — an experiment harness pointing a language model at Lexicon
//! Grammaticae, and Lexicon Grammaticae at a language model.
//!
//! # What is actually being measured
//!
//! "How well does a language model handle LG, and vice versa" is two questions,
//! and they need different instruments:
//!
//! **Model → LG.** Does the model agree with the engine about grammaticality?
//! The engine ships labelled data for exactly this — `MUST_REJECT` and
//! `MUST_ACCEPT` in its negative ratchet are hand-checked minimal pairs. Score
//! the model on them and you get a confusion matrix against a rule-based
//! ground truth ([`agreement`]).
//!
//! **LG → model.** Can the engine tell the model something it does not know?
//! The sharp version is the masked slot: take a sentence with a hole, offer
//! candidate fillers, and compare the model's ranking with the engine's
//! VERDICT on each filled sentence ([`masked`]). Where they disagree is where
//! one of them is wrong, and each disagreement is a concrete example rather
//! than an aggregate.
//!
//! # Why this is a separate crate
//!
//! The ML quarantine. `tests/quarantine.rs` in the engine exists to keep Burn
//! out of every default build, and the way to experiment with a real model
//! without eroding that is to put the experiment somewhere the engine and the
//! agent cannot see. The dependency edge runs **lexi_test → {engine, lexi}**
//! and never back; nothing in this crate is reachable from `lg` or `lexi`.
//!
//! # Running without weights
//!
//! A real model needs weights that are downloaded, not authored, and are
//! gitignored. Everything here therefore works against the [`LanguageModel`]
//! trait, with a deterministic [`StubModel`] that needs no weights at all — so
//! the harness is testable, and a clone with no model still builds and passes.
//! [`model::load_default`] returns the real backend when weights are present
//! and the stub otherwise, saying which it chose.

pub mod agreement;
pub mod generator;
pub mod chat;
pub mod gguf;
pub mod gptneox;
pub mod grounding;
pub mod grammar_net;
pub mod masked;
pub mod model;
pub mod onnx;
pub mod recall;
pub mod safetensors;
pub mod models;
pub mod store;
pub mod tools;
pub mod enkyklios;
pub mod grade5;
pub mod intellectus;

/// GPU inference via llama.cpp's Vulkan backend. Behind a feature because it
/// builds llama.cpp from source and needs a system Vulkan toolchain.
#[cfg(feature = "vulkan")]
pub mod vulkan;

pub use agreement::{Agreement, Disagreement};
pub use masked::{FillerVerdict, MaskedTrial};
pub use model::{LanguageModel, StubModel};
pub use store::Run;
pub use onnx::OnnxModel;

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

/// Build the engine, ready to judge. Loading the lexicon and instantiating
/// ~127k patterns takes a few seconds, so callers should do this once.
pub fn engine() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// The engine's verdict on a sentence, as the harness needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub sentence: String,
    /// Whether the validator accepts it.
    pub valid: bool,
    /// Why not, when it does not.
    pub issues: Vec<String>,
    /// The sense checker's score, when it has an opinion. `None` is its usual
    /// answer and must not be read as approval.
    pub plausibility: Option<f32>,
    /// Graded misgivings — odd, not wrong. See the engine's `CoherenceResult`.
    pub notes: Vec<String>,
}

/// The sentences of one typed turn.
///
/// A turn is what the user typed; a SENTENCE is what the engine judges. Before
/// this existed the two were the same thing, so
/// "I am interested. Where does my name originate?" was validated as one string
/// and rejected — correct in the narrow sense, since it is not one sentence,
/// but it punished ordinary typing and put a data point in the agreement tally
/// about a string neither side had been asked to rule on.
///
/// `utils::split_sentences` does the work, including knowing that an
/// abbreviation's full stop is not a terminator. That part is load-bearing:
/// without it "Martin Luther King Jr. died in 1968." splits into a name and
/// "died in 1968.", which is not a sentence, so splitting would MANUFACTURE
/// rejects rather than remove them. See
/// `examples/probe_multi_sentence.rs`, which measures both directions.
///
/// Guaranteed non-empty, and length one for ordinary input — it runs on every
/// turn, so it has to be invisible when there is nothing to split.
pub fn split_turn(input: &str) -> Vec<String> {
    let parts = lexicon_grammaticae::utils::split_sentences(input);
    if parts.is_empty() {
        vec![input.to_string()]
    } else {
        parts
    }
}

/// Ask the engine about a sentence.
pub fn judge(validator: &Validator, sentence: &str) -> Verdict {
    let d = validator.validate(sentence);
    Verdict {
        sentence: sentence.to_string(),
        valid: matches!(d.result, lexicon_grammaticae::ValidationResult::Valid),
        issues: d.grammar_issues.clone(),
        plausibility: d.sense.as_ref().map(|s| s.plausibility),
        notes: d.sense.as_ref().map(|s| s.notes.clone()).unwrap_or_default(),
    }
}