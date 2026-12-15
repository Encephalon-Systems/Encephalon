//! Why people do things: a NEED, the act that meets it, the kinds of thing
//! that serve it, and where a child expects to go for it.
//!
//! "Jason is thirsty. Where will Jason go?" is answerable only with knowledge
//! the passage never states — that a thirsty person wants a drink and drinks
//! are kept in the kitchen. That is commonsense, the kind a fifth grader
//! brings to every story, so it lives here as a small explicit table rather
//! than being inferred from co-occurrence in any one benchmark. Two things
//! keep it honest:
//!
//! - **A prediction is hedged.** Where someone WILL go is a guess about a
//!   person's choice; the reply says "probably", and the evidence names the
//!   need and the commonsense step, so "why?" shows the whole chain.
//! - **What serves a need comes from the TAXONOMY, not a word list.** The
//!   milk serves thirst because the engine's taxonomy files milk under
//!   beverage; an apple serves hunger because it is a food. A thing the
//!   taxonomy cannot place serves nothing here, and an explanation that rests
//!   on it is "I don't know" — never a guessed motive.
//!
//! The state may be any thesaurus synonym of the seed (starving, sleepy), so
//! the table holds one row per need, not per word.
//!
//! Two readers use it: the story reader (`reading/world.rs`), for a passage,
//! and `thinking`, for a need the user stated in a single turn ("Jason is
//! thirsty." is a fact for memory, not a story — one sentence never is).

use std::sync::OnceLock;

use lexicon_grammaticae::lexicon::semantics::WordNet;
use lexicon_grammaticae::lexicon::thesaurus;

pub(super) struct Need {
    /// The state as a seed adjective.
    pub state: &'static str,
    /// What the need makes someone want to do.
    pub act: &'static str,
    /// Taxonomy categories whose members serve the need.
    pub serves: &'static [&'static str],
    /// What the commonsense step calls those things.
    pub things: &'static str,
    /// Where a child expects to go to meet it, and why.
    pub place: &'static str,
    pub because: &'static str,
}

pub(super) const NEEDS: &[Need] = &[
    Need { state: "hungry", act: "eat", serves: &["food"], things: "food",
           place: "kitchen", because: "food is kept in the kitchen" },
    Need { state: "thirsty", act: "drink", serves: &["beverage"], things: "drinks",
           place: "kitchen", because: "drinks are kept in the kitchen" },
    Need { state: "tired", act: "sleep", serves: &["nightclothes", "bed"], things: "things to sleep in",
           place: "bedroom", because: "people sleep in the bedroom" },
    Need { state: "bored", act: "play", serves: &["game", "toy"], things: "games and toys",
           place: "garden", because: "the garden is a place to play" },
];

pub(super) fn wordnet() -> &'static WordNet {
    static WN: OnceLock<WordNet> = OnceLock::new();
    WN.get_or_init(WordNet::new)
}

/// The need a state adjective names: the seed itself or one of its
/// thesaurus synonyms ("starving" -> hungry).
pub(super) fn need_named(state: &str) -> Option<&'static Need> {
    NEEDS.iter().find(|n| n.state == state).or_else(|| {
        let synonyms = thesaurus::synonyms(state);
        NEEDS.iter().find(|n| synonyms.iter().any(|s| s == n.state))
    })
}

/// Does `thing` serve `need`? Only what the taxonomy files under one of the
/// need's categories.
pub(super) fn serves(need: &Need, thing: &str) -> bool {
    let wn = wordnet();
    need.serves.iter().any(|c| thing == *c || wn.is_a(thing, c))
}
