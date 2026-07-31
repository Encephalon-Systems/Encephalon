// src/decisions/function_word_selector.rs — Choose function words by intent.
//
// The other selectors in this module fill a slot by part of speech, often at
// random (see verb_selector's `rng.gen_range`). That is fine for open-class
// words, where any noun will do, but wrong for function words: an adverbial
// clause needs a *subordinator* ("when", "because"), never a coordinator
// ("and"), and if the engine means to express obligation it should reach for
// "must", not a random modal.
//
// This selector is the deliberate alternative. It is a thin, intent-facing
// wrapper over the `function_words` knowledge base: ask for a communicative
// intent (Obligation, NegativeCondition, Time…) and get back the canonical word,
// or ask for the set of function words that are safe to drop into a given
// syntactic position. No randomness lives here — callers that want variety can
// pick from the returned set themselves.

use crate::function_words::{self, Category, Function, FunctionWord};

pub struct FunctionWordSelector;

impl Default for FunctionWordSelector {
    fn default() -> Self {
        Self::new()
    }
}

impl FunctionWordSelector {
    pub fn new() -> Self {
        Self
    }

    /// The canonical function word expressing `intent`, if the KB has one:
    /// `for_intent(Function::Obligation)` -> "must".
    pub fn for_intent(&self, intent: Function) -> Option<&'static str> {
        function_words::select(intent).map(|fw| fw.word)
    }

    /// A modal expressing `intent` — restricted to the modal category so callers
    /// filling a `[modal] + base verb` slot never get a non-modal back.
    /// `modal_for(Function::Ability)` -> "can".
    pub fn modal_for(&self, intent: Function) -> Option<&'static str> {
        function_words::by_function(intent)
            .into_iter()
            .find(|fw| fw.category == Category::Modal)
            .map(|fw| fw.word)
    }

    /// A subordinating conjunction expressing `intent`.
    /// `subordinator_for(Function::NegativeCondition)` -> "unless".
    pub fn subordinator_for(&self, intent: Function) -> Option<&'static str> {
        function_words::by_function(intent)
            .into_iter()
            .find(|fw| fw.category == Category::Subordinator)
            .map(|fw| fw.word)
    }

    /// The subordinating conjunctions that are safe to open an *adverbial* clause
    /// with. This excludes the complementiser "that" (which heads a content
    /// clause, not an adverbial one) and the comparative "than", so a generator
    /// filling an adverbial-clause conjunction slot cannot produce "that it
    /// rains, I stay" or a coordinating "and it rains, I stay".
    pub fn adverbial_subordinators(&self) -> Vec<&'static str> {
        function_words::by_category(Category::Subordinator)
            .into_iter()
            .filter(|fw| {
                !fw.serves(Function::Complementizer) && !fw.serves(Function::Comparison)
            })
            .map(|fw| fw.word)
            .collect()
    }

    /// Every function word that can serve `intent`, most-typical first — for
    /// callers that want to choose among near-synonyms rather than take the one
    /// canonical word.
    pub fn options_for(&self, intent: Function) -> Vec<&'static FunctionWord> {
        function_words::by_function(intent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intent_maps_to_the_canonical_word() {
        let s = FunctionWordSelector::new();
        assert_eq!(s.for_intent(Function::Obligation), Some("must"));
        assert_eq!(s.for_intent(Function::NegativeCondition), Some("unless"));
        assert_eq!(s.modal_for(Function::Ability), Some("can"));
        assert_eq!(s.subordinator_for(Function::Cause), Some("because"));
    }

    #[test]
    fn modal_for_never_returns_a_non_modal() {
        let s = FunctionWordSelector::new();
        // "for" and "because" serve Cause but are not modals; the modal filter
        // must skip them (Cause has no modal, so None is correct here).
        assert_eq!(s.modal_for(Function::Cause), None);
    }

    #[test]
    fn adverbial_subordinators_exclude_complementiser_and_comparative() {
        let s = FunctionWordSelector::new();
        let subs = s.adverbial_subordinators();
        assert!(subs.contains(&"when"));
        assert!(subs.contains(&"unless"));
        assert!(subs.contains(&"because"));
        assert!(!subs.contains(&"that"), "complementiser 'that' is not adverbial");
        assert!(!subs.contains(&"than"), "comparative 'than' is not adverbial");
    }
}
