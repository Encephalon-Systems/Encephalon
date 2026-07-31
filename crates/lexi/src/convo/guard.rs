// src/convo/guard.rs - Behavioral guardrails for the dialogue-act model.
//
// The raw classifier always returns *some* class, even for empty input, a
// rambling monologue, or gibberish it has never seen. That is exactly when a
// confident-but-wrong "understanding" is most harmful to a caller acting on it.
// This layer wraps inference with three guards:
//
//   1. Input shape  — empty / whitespace-only turns yield `Empty`; turns far
//                     longer than anything the model trained on are treated as
//                     out-of-distribution and never confidently classified.
//   2. Confidence   — the winning act must clear `MIN_CONFIDENCE`.
//   3. Margin       — it must beat the runner-up by at least `MIN_MARGIN`, so a
//                     near-tie between two acts abstains rather than guesses.
//
// Failing any guard returns `Uncertain` (which still surfaces the best guess and
// its confidence, so a caller can fall back to the rule-based path) or `Empty`.
// The model can still only READ the Validator; this adds no engine coupling.

use lexicon_grammaticae::validator::Validator;

use super::features::{encode, FEATURE_DIM};
use super::train::{self, InferModel};
use super::{act_name, id_act, Act};

/// Turns longer than this are out-of-distribution (the model trained on short
/// conversational moves), so they are never confidently classified.
pub const MAX_TOKENS: usize = 60;
/// The winning act must reach at least this softmax probability.
pub const MIN_CONFIDENCE: f32 = 0.45;
/// ...and beat the runner-up act by at least this much.
pub const MIN_MARGIN: f32 = 0.12;

/// The guarded verdict for one conversational turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Understanding {
    /// Confident: the model cleared every guard.
    Act { act: Act, confidence: f32 },
    /// Below the confidence/margin bar (or out-of-distribution length). The best
    /// guess and its confidence are still reported so callers can decide.
    Uncertain { best: Act, confidence: f32 },
    /// No usable input (empty or whitespace-only).
    Empty,
}

impl Understanding {
    /// The act only when the model was confident; `None` otherwise. Use this when
    /// a wrong guess is worse than no answer.
    pub fn confident_act(self) -> Option<Act> {
        match self {
            Understanding::Act { act, .. } => Some(act),
            _ => None,
        }
    }
}

/// Classify a conversational turn, applying the input/confidence/margin guards.
pub fn understand(model: &InferModel, validator: &Validator, utterance: &str) -> Understanding {
    let tokens: Vec<String> = utterance.split_whitespace().map(|w| w.to_string()).collect();
    if tokens.is_empty() {
        return Understanding::Empty;
    }

    let tags = validator.get_tags(utterance);
    let feats = encode(&tokens, &tags);
    let dist = train::distribution(model, &[feats], FEATURE_DIM);
    let Some(row) = dist.into_iter().next() else {
        return Understanding::Empty;
    };

    // Top-1 and top-2 probabilities.
    let (mut best, mut second) = (0usize, usize::MAX);
    for i in 1..row.len() {
        if row[i] > row[best] {
            second = best;
            best = i;
        } else if second == usize::MAX || row[i] > row[second] {
            second = i;
        }
    }
    let confidence = row[best];
    let margin = confidence - row.get(second).copied().unwrap_or(0.0);
    let act = id_act(best).expect("argmax in range");

    let out_of_distribution = tokens.len() > MAX_TOKENS;
    if out_of_distribution || confidence < MIN_CONFIDENCE || margin < MIN_MARGIN {
        Understanding::Uncertain { best: act, confidence }
    } else {
        Understanding::Act { act, confidence }
    }
}

/// One-line, human-readable rendering of a verdict (used by the trainer demo).
pub fn describe(u: Understanding) -> String {
    match u {
        Understanding::Act { act, confidence } => {
            format!("{:<12} ({:>5.1}%)", act_name(act), confidence * 100.0)
        }
        Understanding::Uncertain { best, confidence } => {
            format!("uncertain    ({:>5.1}%, best: {})", confidence * 100.0, act_name(best))
        }
        Understanding::Empty => "empty        (no input)".to_string(),
    }
}
