// src/science/mod.rs — Structured scientific knowledge.
//
// A home for factual, ontological knowledge about the physical world — distinct
// from the lexicon (which knows parts of speech and word senses) and the math
// engine (which computes). The first domain is `particles`: what kinds of
// subatomic particles exist and how they are classified.

pub mod chemistry;
pub mod particles;

pub use particles::{Composition, Family, Particle, Statistics, Status};

/// Capitalise the first letter of each word — for displaying the lowercase names
/// stored in the knowledge bases. Shared by the science submodules.
pub(crate) fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
