//! The engine as a TOOL the model consults, rather than a judge that grades it
//! afterwards.
//!
//! Everywhere else in this crate the arrow points one way: the model speaks and
//! the validator marks the answer. That leaves the engine's actual KNOWLEDGE
//! unused. `math::calc` can differentiate; `science` holds all 118 elements and
//! the particle ontology; the thesaurus holds definitions, synonyms and
//! antonyms. A 1.5B reasoning model asked for `2 + 2` spends four hundred
//! tokens of chain-of-thought on a question the CAS answers exactly, instantly,
//! and without a chance of being wrong.
//!
//! Two kinds of result, and the distinction is the whole design:
//!
//!   * [`Kind::Computed`] — the engine DERIVED it (arithmetic, algebra,
//!     calculus, the truth of a numeric claim). It is the answer. The model is
//!     skipped entirely, because a paraphrase of an exact result can only lose
//!     information, and a 1.5B model asked to restate "4" sometimes doesn't.
//!   * [`Kind::LookedUp`] — the engine KNOWS it (a definition, an element, a
//!     synonym set). That is prose, and the model phrases prose better than a
//!     template does, so it goes into the prompt as a fact to be used rather
//!     than replacing the reply. This is grounding, not routing.
//!
//! What this is NOT: it does not touch scoring. The model still scores every
//! sentence and the agreement tally still records it, so consulting the engine
//! for a reply cannot quietly flatter the model/engine comparison this crate
//! exists to measure.

use lexicon_grammaticae::lexicon::Lexicon;

/// How the engine came by an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Derived by the CAS. Exact, and final.
    Computed,
    /// Retrieved from a knowledge base. True, but still wants phrasing.
    LookedUp,
}

/// An answer the engine produced on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Consulted {
    pub kind: Kind,
    pub answer: String,
}

impl Consulted {
    /// Should the model be skipped and this printed as the reply?
    pub fn is_final(&self) -> bool {
        self.kind == Kind::Computed
    }

    /// A looked-up result rendered for the system prompt, in the same shape as
    /// [`crate::recall::as_prompt_block`] so the two concatenate cleanly.
    ///
    /// Empty for a computed answer: that path never reaches the model, and
    /// emitting a block for it would put the same fact in twice on a caller
    /// that forgot to check [`Self::is_final`].
    ///
    /// Collapsed to one line and capped. A multi-paragraph definition dropped
    /// into a chat prompt does not read as a fact — it reads as the start of
    /// the transcript, and small models continue it instead of using it.
    pub fn as_prompt_block(&self) -> String {
        if self.is_final() {
            return String::new();
        }
        let mut flat = self.answer.split_whitespace().collect::<Vec<_>>().join(" ");
        if flat.chars().count() > MAX_FACT_CHARS {
            flat = flat.chars().take(MAX_FACT_CHARS).collect::<String>();
            flat.push('…');
        }
        format!(" Reference (from a dictionary, true — use it, do not contradict it): {flat}")
    }
}

/// How much of a looked-up answer reaches the prompt. Roughly a long sentence.
const MAX_FACT_CHARS: usize = 240;

/// Ask the engine whether it can answer `input` itself.
///
/// Returns `None` for ordinary conversation, which is most turns.
pub fn consult(lexicon: &Lexicon, input: &str) -> Option<Consulted> {
    // Computed first, and ungated. `answer::computed` already demands an
    // operator and a digit before it will hand anything to the CAS, so ordinary
    // prose cannot fall into it and no phrasing test is needed on top.
    if let Some(answer) = lexi::answer::computed(input) {
        return Some(Consulted { kind: Kind::Computed, answer });
    }
    // One gate, and it is narrow on purpose. `answer` recognises its own query
    // frames ("what is X", "define X", "a synonym for X"), so a plain statement
    // already falls through it. The single shape that over-fires is a BARE
    // content word, which `answer` defines on sight — and "hello" is a word in
    // the dictionary. Left ungated, a greeting reaches the model with a
    // definition of "hello" attached as a fact to answer from.
    if is_social(input) {
        return None;
    }
    lexi::answer::answer(lexicon, input).map(|answer| Consulted { kind: Kind::LookedUp, answer })
}

/// A one-word turn that is conversation rather than a lookup.
///
/// Only single words are tested: "hello" is a greeting, but "what does hello
/// mean" is a question about the word and should be answered. Deliberately a
/// list and not a parser — this decides whether to ATTACH a true fact to a
/// prompt, so a miss costs a less-grounded reply and a false hit an irrelevant
/// one. Neither is worth more machinery than this.
fn is_social(input: &str) -> bool {
    let word = input.trim().trim_end_matches(['.', '!', '?', ',']).to_lowercase();
    if word.contains(char::is_whitespace) {
        return false;
    }
    matches!(
        word.as_str(),
        "hello"
            | "hi"
            | "hey"
            | "yo"
            | "greetings"
            | "thanks"
            | "thank"
            | "cheers"
            | "ok"
            | "okay"
            | "yes"
            | "yeah"
            | "no"
            | "nope"
            | "sure"
            | "please"
            | "sorry"
            | "bye"
            | "goodbye"
            | "right"
            | "really"
            | "maybe"
            | "well"
            | "so"
            | "oh"
            | "wow"
            | "nice"
            | "cool"
            | "good"
            | "great"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lexicon() -> Lexicon {
        crate::engine()
    }

    /// The complaint that started this: a reasoning model thinking about 2 + 2.
    #[test]
    fn arithmetic_is_computed_and_final() {
        for q in ["2 + 2", "What is 2 + 2?", "what's 2+2?", "12 times 12"] {
            let c = consult(&Lexicon::new(), q).unwrap_or_else(|| panic!("{q:?} unanswered"));
            assert_eq!(c.kind, Kind::Computed, "{q:?} -> {c:?}");
            assert!(c.is_final(), "{q:?}");
            assert!(c.as_prompt_block().is_empty(), "a final answer needs no prompt block");
        }
        assert!(consult(&Lexicon::new(), "2 + 2").unwrap().answer.contains('4'));
    }

    /// Calculus and algebra are computed too — the point is not that the engine
    /// can add, it is that anything the CAS derives beats a sampled guess.
    #[test]
    fn the_cas_answers_beyond_arithmetic() {
        let d = consult(&Lexicon::new(), "What is the derivative of x^2?").unwrap();
        assert_eq!(d.kind, Kind::Computed);
        assert!(d.answer.contains("2*x") || d.answer.contains("2x"), "{d:?}");

        let s = consult(&Lexicon::new(), "solve x + 3 = 7").unwrap();
        assert_eq!(s.kind, Kind::Computed);
        assert!(s.answer.contains('4'), "{s:?}");

        let r = consult(&Lexicon::new(), "What is the square root of 16?").unwrap();
        assert_eq!(r.kind, Kind::Computed);
        assert!(r.answer.contains('4'), "{r:?}");
    }

    /// A definition is grounding, not an answer: it must reach the model as a
    /// fact and must NOT replace the reply.
    #[test]
    fn a_definition_grounds_the_model_instead_of_replacing_it() {
        let c = consult(&lexicon(), "What is a dog?").expect("dog is in the lexicon");
        assert_eq!(c.kind, Kind::LookedUp);
        assert!(!c.is_final());
        let block = c.as_prompt_block();
        assert!(block.starts_with(" Reference"), "{block:?}");
        assert!(!block.contains('\n'), "a prompt fact is one line: {block:?}");
    }

    /// The gate. Without it every greeting carries a dictionary entry into the
    /// prompt — verified by the second half, which is what the gate lets past.
    #[test]
    fn a_greeting_is_not_a_lookup_but_a_bare_topic_is() {
        let l = lexicon();
        for social in ["hello", "Hi!", "thanks", "ok", "no"] {
            assert_eq!(consult(&l, social), None, "{social:?}");
        }
        assert_eq!(consult(&l, "I saw a dog."), None);
        for lookup in ["What is a dog?", "define dog", "helium", "a synonym for happy"] {
            assert!(consult(&l, lookup).is_some(), "{lookup:?}");
        }
    }

    /// Statements still reach the model untouched even when they contain a word
    /// the engine could define — the reply to "I like helium." is conversation,
    /// not an element datasheet.
    #[test]
    fn a_statement_about_a_known_word_is_left_alone() {
        assert_eq!(consult(&lexicon(), "I like helium."), None);
    }

    #[test]
    fn a_long_definition_is_capped_to_one_prompt_line() {
        let c = Consulted {
            kind: Kind::LookedUp,
            answer: "word: ".to_string() + &"very long ".repeat(200),
        };
        let block = c.as_prompt_block();
        assert!(block.chars().count() < MAX_FACT_CHARS + 120, "{}", block.len());
        assert!(block.ends_with('…'));
    }
}
