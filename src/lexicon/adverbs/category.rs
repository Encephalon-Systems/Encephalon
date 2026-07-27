// lexicon/adverbs/category.rs - Per-adverb semantic class for grammatical reasoning.
//
// The seven adverb sublexicons (manner, time, place, degree, frequency,
// connective, affirmation) each know exactly what kind of adverb they hold, but
// until now that knowledge was thrown away at load time: every word went in as a
// flat `WordType::Adverb`. This registry keeps it, so the validator can tell
// "very bad" (degree, licensed as a predicate-adjective premodifier) apart from
// "gently bad" (manner, not licensed).
//
// The registry is a process-global populated once at adverb-load time, mirroring
// `lexicon::nouns::animacy` (and, under that, the `WORD_TYPE_CACHE` pattern in
// `lexicon/mod.rs`). Lookups are best-effort: a word that was never loaded
// returns an empty set, which callers must treat as "no opinion" and fall back
// to their previous behaviour. That is the common case for the ~671 bulk
// adverbs, which arrive from `bulk_vocab` with no category at all.
//
// A word may hold SEVERAL categories, and that is deliberate rather than a bug
// to be deduplicated away: "increasingly" is listed under both degree and
// manner, "just" is degree and time. Callers ask permissive questions
// (`is_degree`, `is_manner_only`) so a multi-category word keeps every licence
// any one of its categories grants it.

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

/// Semantic class of an adverb, one bit per sublexicon. A word may carry more
/// than one bit; see the module comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdvCategory(u8);

impl AdvCategory {
    pub const MANNER: AdvCategory = AdvCategory(1 << 0);
    pub const TIME: AdvCategory = AdvCategory(1 << 1);
    pub const PLACE: AdvCategory = AdvCategory(1 << 2);
    pub const DEGREE: AdvCategory = AdvCategory(1 << 3);
    pub const FREQUENCY: AdvCategory = AdvCategory(1 << 4);
    pub const CONNECTIVE: AdvCategory = AdvCategory(1 << 5);
    pub const AFFIRMATION: AdvCategory = AdvCategory(1 << 6);
    /// Viewpoint/domain and evaluative adverbs ("politically", "notoriously").
    /// Cross-cuts the others: most viewpoint adverbs are also tagged MANNER.
    pub const VIEWPOINT: AdvCategory = AdvCategory(1 << 7);
    pub const NONE: AdvCategory = AdvCategory(0);

    /// True if `self` carries every bit in `other`.
    pub fn has(self, other: AdvCategory) -> bool {
        self.0 & other.0 == other.0 && other.0 != 0
    }

    /// True if `self` carries any bit in `other`.
    pub fn has_any(self, other: AdvCategory) -> bool {
        self.0 & other.0 != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn union(self, other: AdvCategory) -> AdvCategory {
        AdvCategory(self.0 | other.0)
    }
}

static REGISTRY: Lazy<Mutex<HashMap<String, AdvCategory>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// Record that `word` belongs to `cat`, keeping any category it already had.
/// Accumulating rather than overwriting makes the result independent of
/// sublexicon load order for words listed in two files.
pub fn tag(word: &str, cat: AdvCategory) {
    if let Ok(mut reg) = REGISTRY.lock() {
        let key = word.to_lowercase();
        let merged = reg
            .get(&key)
            .copied()
            .unwrap_or(AdvCategory::NONE)
            .union(cat);
        reg.insert(key, merged);
    }
}

/// Tag many words at once with the same category.
pub fn tag_many(words: &[&str], cat: AdvCategory) {
    for w in words {
        tag(w, cat);
    }
}

/// Every category recorded for `word`, or `AdvCategory::NONE` if the word was
/// never tagged (an uncategorised bulk adverb, or not an adverb at all).
pub fn category_of(word: &str) -> AdvCategory {
    REGISTRY
        .lock()
        .ok()
        .and_then(|reg| reg.get(&word.to_lowercase()).copied())
        .unwrap_or(AdvCategory::NONE)
}

/// True if `word` is known to be a degree adverb ("very", "extremely",
/// "somewhat"). These are the adverbs that freely premodify an adjective.
pub fn is_degree(word: &str) -> bool {
    category_of(word).has(AdvCategory::DEGREE)
}

/// True if `word` is tagged manner and carries NO category that would license
/// it as an adjective premodifier. Three categories are a licence:
///
///   - DEGREE      — "very bad", "extremely odd"
///   - AFFIRMATION — "truly bad", "genuinely odd"
///   - VIEWPOINT   — "politically untenable", "notoriously cruel"
///
/// so a word carrying any of those bits answers `false` even when it is also
/// tagged manner. That overlap is the normal case, not an edge case: see
/// `adverbs/viewpoint.rs` for why the viewpoint bit had to be authored
/// separately from the manner sublexicon.
///
/// Callers use this as a *reject* predicate, so the conservative direction is to
/// answer `false` when unsure: an untagged bulk adverb returns `false`.
pub fn is_manner_only(word: &str) -> bool {
    let c = category_of(word);
    c.has(AdvCategory::MANNER)
        && !c.has_any(
            AdvCategory::DEGREE
                .union(AdvCategory::AFFIRMATION)
                .union(AdvCategory::VIEWPOINT),
        )
}

/// Number of adverbs carrying at least one category. Diagnostics only.
pub fn tagged_count() -> usize {
    REGISTRY.lock().map(|r| r.len()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_accumulate_across_sublexicons() {
        tag("testword_multi", AdvCategory::MANNER);
        tag("testword_multi", AdvCategory::DEGREE);
        let c = category_of("testword_multi");
        assert!(c.has(AdvCategory::MANNER));
        assert!(c.has(AdvCategory::DEGREE));
        // A word carrying a degree licence is never "manner only".
        assert!(!is_manner_only("testword_multi"));
    }

    #[test]
    fn unknown_words_have_no_opinion() {
        assert!(category_of("testword_never_loaded").is_empty());
        assert!(!is_manner_only("testword_never_loaded"));
        assert!(!is_degree("testword_never_loaded"));
    }
}
