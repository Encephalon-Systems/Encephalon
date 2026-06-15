// lexicon/nouns/animacy.rs - Per-noun animacy tags for semantic reasoning.
//
// Every noun loaded from the `lexicon/nouns` sublexicon is tagged with a coarse
// animacy class so the coherence checker can reason about which subjects can
// perform sentient/animate actions without guessing:
//
//   - animals and people -> Animate   ("the dog runs", "the woman thinks")
//   - everything else     -> Inanimate ("rock", "table", "river", "soup")
//
// The tag is authoritative: it is consulted by the coherence checker before the
// older `SemanticField`-derived heuristic, so a noun the field map never
// classified (returning "no opinion") now still gets correct animacy reasoning,
// and a homograph-risky animal (e.g. "seal", "swallow") is reliably Animate
// rather than mis-flagged.
//
// The registry is a process-global populated once at noun-load time, mirroring
// the existing `WORD_TYPE_CACHE` pattern in `lexicon/mod.rs`. Lookups are
// best-effort: a word that was never loaded returns `None`, which callers treat
// as "no opinion" (falling back to their previous behaviour).

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

/// Coarse animacy of a noun. `Animate` covers self-propelled, potentially
/// sentient beings (animals, people); `Inanimate` covers objects, places,
/// substances, body parts, abstractions, and plants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Animacy {
    Animate,
    Inanimate,
}

static REGISTRY: Lazy<Mutex<HashMap<String, Animacy>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// Record `word`'s animacy. `Animate` is sticky: once a word is tagged animate,
/// a later `Inanimate` call does not downgrade it. This makes the result
/// independent of sublexicon load order for the handful of words that appear in
/// both an animate and an inanimate list (e.g. "fish", "chicken" — an animal and
/// a food), resolving them to `Animate` so a sentence like "the fish swims" is
/// never mis-flagged as an inanimate subject.
pub fn tag(word: &str, a: Animacy) {
    if let Ok(mut reg) = REGISTRY.lock() {
        let key = word.to_lowercase();
        match reg.get(&key) {
            Some(Animacy::Animate) => {} // never downgrade animate -> inanimate
            _ => { reg.insert(key, a); }
        }
    }
}

/// Tag many words at once with the same animacy (honouring the `Animate`-sticky
/// rule in [`tag`]).
pub fn tag_many(words: &[&str], a: Animacy) {
    for w in words {
        tag(w, a);
    }
}

/// Look up a noun's animacy. `None` means the word was never tagged (e.g. it is
/// not a sublexicon noun) — callers should treat this as "no opinion".
pub fn lookup(word: &str) -> Option<Animacy> {
    REGISTRY.lock().ok().and_then(|reg| reg.get(&word.to_lowercase()).copied())
}

/// (animate, inanimate) counts — used for the load-time summary line.
pub fn counts() -> (usize, usize) {
    REGISTRY
        .lock()
        .map(|reg| {
            let animate = reg.values().filter(|&&a| a == Animacy::Animate).count();
            (animate, reg.len() - animate)
        })
        .unwrap_or((0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::Lexicon;

    #[test]
    fn nouns_are_tagged_with_animacy() {
        let mut lex = Lexicon::new();
        lex.load_all();

        // Inanimate: objects, places, substances, body parts, nature.
        for w in ["rock", "table", "hammer", "river", "mountain", "soup", "bone"] {
            assert_eq!(lookup(w), Some(Animacy::Inanimate), "{} should be inanimate", w);
        }
        // Animate: animals and people.
        for w in ["dog", "cat", "lion", "elephant", "doctor", "nurse"] {
            assert_eq!(lookup(w), Some(Animacy::Animate), "{} should be animate", w);
        }
        // Plurals inherit their singular's animacy.
        assert_eq!(lookup("dogs"), Some(Animacy::Animate));
        assert_eq!(lookup("rocks"), Some(Animacy::Inanimate));
    }

    #[test]
    fn animate_tag_is_sticky() {
        // A word loaded as both an animal (animate) and a food (inanimate)
        // resolves to Animate regardless of load order, so "the fish swims" is
        // never mis-flagged as an inanimate subject.
        let mut lex = Lexicon::new();
        lex.load_all();
        assert_eq!(lookup("fish"), Some(Animacy::Animate));
        assert_eq!(lookup("chicken"), Some(Animacy::Animate));
    }
}
