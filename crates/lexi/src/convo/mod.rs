// Each consumer pulls this whole module in via `#[path]` and uses only part of
// it — the `lexi` binary wants inference, `examples/convo.rs` wants training —
// so dead_code fires on whichever half the current consumer does not call. The
// items are the module's API, not abandoned code, and deleting them to silence
// the lint would break the other consumer. Scoped to this module only.
#![allow(dead_code)]

// src/convo/ - Quarantined conversational-understanding model (Burn).
//
// ================================ QUARANTINE =================================
// Like src/ml/ and src/textgen/, this folder is a sealed, read-only companion to
// the grammar engine. It is NOT declared in src/lib.rs or src/main.rs and never
// links Burn into the library/binary. It is compiled only when an example pulls
// it in via `#[path = ...]` under the off-by-default `ml` feature. It only READS
// the public engine API (the Lexicon for words, the Validator's POS tagger for
// structure) and its only output is its own learned weights under
// src/convo/model/. It can never feed back into the engine.
// ============================================================================
//
// Task: conversational *understanding* — the third model, complementing the
// grammaticality classifier (src/ml/) and the sentence generator (src/textgen/).
// Where those judge and produce single sentences, this one comprehends a
// conversational turn: it classifies an utterance by its DIALOGUE ACT — the
// communicative move the speaker is making.
//
// The act taxonomy mirrors the rule-based moves Lexi already recognises in
// src/answer/conversation.rs (greeting, farewell, thanks, well-being check,
// identity, capability), plus the core acts every dialogue needs (affirm,
// negate, question, statement). The model learns these neurally instead of by
// hand-written string matches:
//
//   1. data.rs synthesises utterances from per-act templates. The GENERATING
//      act is the ground-truth label (template-grounded supervision — the
//      standard way to bootstrap an intent classifier). Content-bearing acts
//      (question/statement) draw their nouns/verbs/adjectives from the live
//      Lexicon, so every vocabulary expansion widens the training distribution.
//   2. features.rs encodes each utterance as a hashed lexical bag (so cue words
//      like "hello"/"thanks"/"who" are learnable without being hard-coded) plus
//      POS-structure and positional cues from the Validator's tagger.
//   3. model.rs is a small Burn MLP; train.rs fits it with the same hand-written
//      Adam loop used by src/ml/, printing accuracy per epoch.
//
// Run the trainer with:
//   cargo run --release --example convo --features ml

pub mod data;
pub mod features;
pub mod guard;
pub mod model;
pub mod postcard_recorder;
pub mod train;

/// Where the trained weights are written (PostcardFileRecorder appends `.postcard`).
///
/// Anchored to the owning crate via `CARGO_MANIFEST_DIR` rather than the process
/// working directory. Before the workspace split the crate root WAS the repo
/// root, so a bare "src/convo/model/intent" happened to resolve; after it, the same
/// string would have pointed at a path that does not exist and the trainer would
/// have written its weights into thin air. The module still writes only its own
/// folder, which is what the quarantine actually promises.
pub const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/convo/model/intent");

/// The dialogue acts the model learns to tell apart. Order is fixed so each maps
/// to a stable class id; `ACTS[id]` is the human-readable name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Greeting,
    Farewell,
    Thanks,
    Wellbeing,
    Identity,
    Capability,
    Affirm,
    Negate,
    Question,
    Statement,
}

/// Every act, in class-id order.
pub const ACTS: [Act; 10] = [
    Act::Greeting,
    Act::Farewell,
    Act::Thanks,
    Act::Wellbeing,
    Act::Identity,
    Act::Capability,
    Act::Affirm,
    Act::Negate,
    Act::Question,
    Act::Statement,
];

/// Number of dialogue-act classes the classifier predicts.
pub const NUM_ACTS: usize = ACTS.len();

/// Class id (0-based) for an act.
pub fn act_id(a: Act) -> usize {
    ACTS.iter().position(|x| *x == a).unwrap()
}

/// Map a class id back to its act, or `None` if out of range.
pub fn id_act(id: usize) -> Option<Act> {
    ACTS.get(id).copied()
}

/// Short, human-readable label for an act (used in trainer output).
pub fn act_name(a: Act) -> &'static str {
    match a {
        Act::Greeting => "greeting",
        Act::Farewell => "farewell",
        Act::Thanks => "thanks",
        Act::Wellbeing => "well-being",
        Act::Identity => "identity",
        Act::Capability => "capability",
        Act::Affirm => "affirm",
        Act::Negate => "negate",
        Act::Question => "question",
        Act::Statement => "statement",
    }
}
