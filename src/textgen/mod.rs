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
pub const MODEL_PATH: &str = "src/textgen/model/skeleton";

/// How many previous tags condition the next one (the neural n-gram order).
pub const CONTEXT: usize = 3;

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
