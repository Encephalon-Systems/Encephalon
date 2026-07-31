// answer/science.rs - Particle and element facts from the science KB.

use crate::science::{chemistry::elements, particles};

/// Answer a factual query about a particle or chemical element, or None.
/// `target` is the already-extracted topic (e.g. "graviton", "helium").
pub fn try_science(target: &str) -> Option<String> {
    let last = target.split_whitespace().last().unwrap_or(target);
    for key in [target, last] {
        if let Some(p) = particles::get(key) {
            return Some(p.describe());
        }
        if let Some(e) = elements::get(key) {
            return Some(e.describe());
        }
        // Tolerate a plural topic ("what are gravitons").
        if let Some(sg) = key.strip_suffix('s') {
            if let Some(p) = particles::get(sg) {
                return Some(p.describe());
            }
            if let Some(e) = elements::get(sg) {
                return Some(e.describe());
            }
        }
    }
    None
}
