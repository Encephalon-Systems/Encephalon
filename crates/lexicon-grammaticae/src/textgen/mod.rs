// Each consumer pulls this whole module in via `#[path]` and uses only part of
// it — the `lexi` binary wants inference, `examples/textgen.rs` wants training —
// so dead_code fires on whichever half the current consumer does not call. The
// items are the module's API, not abandoned code, and deleting them to silence
// the lint would break the other consumer. Scoped to this module only.
#![allow(dead_code)]

// src/textgen/ - Quarantined neural sentence-skeleton generator (Burn).
//
// ================================ QUARANTINE =================================
// Like src/ml/, this folder is a sealed, read-only companion to the grammar
// engine. It is NOT declared in src/lib.rs or src/main.rs and never links Burn
// into the library/binary. It is compiled only when an example pulls it in via
// `#[path = ...]` under the off-by-default `ml` feature. It only READS the
// public engine API (the pattern catalogue, the Lexicon, the Validator) and its
// only output is its own learned weights under src/textgen/model/.
// ============================================================================
//
// Task: a *generative* model, complementary to the grammaticality classifier in
// src/ml/. It is a hybrid:
//
//   1. A small Burn MLP learns sentence *skeletons* — sequences of part-of-speech
//      tags — from the engine's own grammar patterns (a neural n-gram over the
//      POS-tag vocabulary: predict the next tag from the previous CONTEXT tags).
//   2. A sampled skeleton is *realized* into a sentence by filling each tag slot
//      with a word of that part of speech from the lexicon.
//   3. The Validator vets each candidate, so only genuinely grammatical sentences
//      are kept.
//
// The neural net supplies novel, well-distributed structure; the lexicon supplies
// the words; the validator guarantees grammaticality.

pub mod corpus;
pub mod model;
pub mod postcard_recorder;
pub mod realize;
pub mod train;

use lexicon_grammaticae::WordType;

/// Where the trained weights are written (PostcardFileRecorder appends `.postcard`).
///
/// Anchored to the owning crate via `CARGO_MANIFEST_DIR` rather than the process
/// working directory. Before the workspace split the crate root WAS the repo
/// root, so a bare "src/textgen/model/skeleton" happened to resolve; after it, the same
/// string would have pointed at a path that does not exist and the trainer would
/// have written its weights into thin air. The module still writes only its own
/// folder, which is what the quarantine actually promises.
pub const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/textgen/model/skeleton");

/// How many previous tags condition the next one (the neural n-gram order).
///
/// Raised from 3 to 7 on evidence, not taste. With a held-out split in place the
/// old trigram reported training accuracy 0.538 against validation 0.537 — the
/// two essentially equal, which is the signature of UNDERFITTING: the model was
/// not memorising its training shapes, it simply could not see enough of the
/// sentence to predict the next tag. A trigram over parts of speech cannot tell
/// "Determiner NounSg VerbSg" opening a clause from the same three tags buried
/// in its middle.
///
/// Measured over 300 sampled skeletons per configuration (the EVAL line the
/// trainer prints), holding everything else fixed:
///
///   order  val acc   clauses   validated (of clauses)   overall
///     3     0.537      81%             80%               64%
///     5     0.564      90%             89%               80%
///     7     0.573      95%             89%               84%
///
/// Stopped at 7: the gain is flattening while the train/validation gap has begun
/// to widen (0.594 vs 0.573, against 0.575 vs 0.564 at order 5), so 9 would start
/// trading generalization for a shrinking return.
///
/// The companion experiment is recorded in corpus.rs: making the training
/// distribution more natural (frequency-weighted, prose oversampled to ~half the
/// data) while leaving the order at 3 made generation markedly WORSE — clause
/// rate 81% -> 62%, overall 64% -> 42%. A richer distribution needs a model that
/// can represent it. Order first, then data.
pub const CONTEXT: usize = 7;

/// Every concrete `WordType`, in a fixed order so each maps to a stable token id.
/// (POS-tag alphabet for the skeleton language model.)
pub const TYPES: [WordType; 23] = [
    WordType::Determiner,
    WordType::QuestionWord,
    WordType::NounSg,
    WordType::NounPl,
    WordType::VerbSg,
    WordType::VerbPl,
    WordType::VerbBase,
    WordType::VerbPast,
    WordType::VerbIng,
    WordType::VerbBe,
    WordType::PronounSubj,
    WordType::PronounObj,
    WordType::PronounSg3,
    WordType::Auxiliary,
    WordType::Adjective,
    WordType::Preposition,
    WordType::Adverb,
    WordType::Conjunction,
    WordType::Apostrophe,
    WordType::Number,
    WordType::Ordinal,
    WordType::Interjection,
    WordType::Unknown,
];

/// Number of real POS tags.
pub const NUM_TAGS: usize = TYPES.len();
/// Pseudo-token marking the start of a sentence (left-padding for the context).
pub const START: usize = NUM_TAGS;
/// Pseudo-token marking the end of a sentence (a generation stop signal).
pub const END: usize = NUM_TAGS + 1;
/// Token-vocabulary size (real tags + START + END).
pub const VOCAB: usize = NUM_TAGS + 2;

/// Map a `WordType` to its token id.
pub fn tag_id(t: &WordType) -> usize {
    TYPES.iter().position(|x| x == t).unwrap_or(NUM_TAGS - 1) // last = Unknown
}

/// Map a token id back to a `WordType`, or `None` for START/END.
pub fn id_tag(id: usize) -> Option<WordType> {
    TYPES.get(id).cloned()
}
