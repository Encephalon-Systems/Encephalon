//! Hooks for the Eternity Edition's oracle (`examples/eternity_aeterna.rs`):
//! the verdicts of Sermo's plan machinery (`sermo_reply`, `speech`), with
//! the model passed in, so the Prolog port of it can be diffed against them.
//! Not for Lexi's own use.
//!
//! A plan is named by the text the engine writes for it: every template
//! reads back to one plan, and two plans never write the same text.

use lexicon_grammaticae::Validator;

use super::{sermo_reply, social, speech};
use crate::sermo::Model;

/// The plan `text` reads back as, written by the engine; None if no plan.
pub fn plan_of(text: &str) -> Option<String> {
    speech::plan_of(text).map(|p| speech::write(&p))
}

/// Whether the plan `text` reads back as fits `input` (and names the
/// user's feeling); None if `text` is no plan.
pub fn plan_fits(input: &str, text: &str) -> Option<bool> {
    let plan = speech::plan_of(text)?;
    Some(sermo_reply::plan_fits(input, &plan) && social::names_the_feeling(input, &plan))
}

/// Whether Lexi may say Sermo's own `text` after `input`.
/// Lexi's guards on the words alone, without the engine's reading.
pub fn free_text_guard(input: &str, text: &str) -> bool {
    sermo_reply::free_text_guard(input, text)
}

pub fn free_text_fits(input: &str, text: &str, validator: &Validator) -> bool {
    sermo_reply::free_text_fits(input, text, validator)
}

/// Every plan reply that could answer `input`, with its filled slots.
pub fn candidates(input: &str, validator: &Validator) -> Vec<(String, usize)> {
    sermo_reply::plan_candidates(input, None, validator).into_iter().map(|(t, _, n)| (t, n)).collect()
}

/// The plans Sermo would say, best first, with their scores.
pub fn chosen(model: &Model, input: &str, previous: Option<&str>, validator: &Validator) -> Vec<(String, f32)> {
    let prompt = model.prompt(previous, input);
    sermo_reply::chosen_plans(model, &prompt, input, None, validator).into_iter().map(|(t, _, s)| (t, s)).collect()
}

/// What Sermo says to `input` where the rules were silent, and whether it
/// was a plan (true) or its own words (false).
pub fn propose(model: &Model, input: &str, previous: Option<&str>, validator: &Validator) -> Option<(String, bool)> {
    sermo_reply::propose_with(model, input, previous, None, true, validator).map(|s| (s.text, s.plan.is_some()))
}
