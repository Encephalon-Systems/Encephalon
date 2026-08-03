// answer/science.rs - Particle and element facts from the science KB.

use crate::science::{chemistry::elements, particles};

/// Answer a factual query about a particle or chemical element, or None.
/// `target` is the already-extracted topic (e.g. "graviton", "helium").
pub fn try_science(target: &str) -> Option<String> {
    // The last-word fallback answers "what are gravitons" and "tell me about
    // helium". It must not answer a phrase that merely ENDS in something the
    // element table can look up: `elements::get` reads a bare integer as an
    // atomic number and a one- or two-letter run as a symbol, so
    // "the square root of 16" came back "Sulfur (S) — element 16" and
    // "what is x if x + 3 = 7" came back Nitrogen. A whole target that is a
    // number or a symbol still resolves — it is only the FALLBACK that is
    // narrowed, because there the token is a fragment of a larger phrase.
    let last = target
        .split_whitespace()
        .last()
        .filter(|w| w.chars().count() > 2 && !w.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or(target);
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

#[cfg(test)]
mod tests {
    use super::try_science;

    #[test]
    fn a_topic_still_resolves() {
        for (q, want) in [
            ("helium", "Helium"),
            ("what are gravitons", "Graviton"),
            ("tell me about helium", "Helium"),
            // A whole target that IS a number or a symbol is an explicit ask.
            ("16", "Sulfur"),
            ("he", "Helium"),
        ] {
            let got = try_science(q).unwrap_or_else(|| panic!("{q:?} unanswered"));
            assert!(got.contains(want), "{q:?} -> {got}");
        }
    }

    /// A phrase that happens to END in a number or a symbol is not an element
    /// query. Both of these used to name an element with total confidence.
    #[test]
    fn a_trailing_number_is_not_an_atomic_number() {
        for q in [
            "the square root of 16",
            "what is x if x + 3 = 7",
            "chapter 8",
            "the answer is 26",
        ] {
            assert_eq!(try_science(q), None, "{q:?}");
        }
    }
}
