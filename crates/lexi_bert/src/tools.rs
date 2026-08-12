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
//!     synonym set, a zoology fact). That is prose, and the model phrases prose
//!     better than a template does, so it goes into the prompt as a fact to be
//!     used rather than replacing the reply. This is grounding, not routing.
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

/// A one-word turn that is conversation rather than a lookup.
///
/// Only single words are tested: "hello" is a greeting, but "what does hello
/// mean" is a question about the word and should be answered. Deliberately a
/// list and not a parser — this decides whether to ATTACH a true fact to a
/// prompt, so a miss costs a less-grounded reply and a false hit an irrelevant
/// one. Neither is worth more machinery than this.
pub fn is_social(input: &str) -> bool {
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

/// Ask the engine, with Enkyklios as a dynamic knowledge source.
///
/// No knowledge-pack name, Prolog filename, or predicate name is embedded in
/// this function. Enkyklios reports the predicates it discovered, and this
/// small compiler matches the words in the user's question to those predicate
/// names. A future grammar/LM layer can replace this compiler with a richer
/// intermediate representation without changing the Enkyklios API.
pub fn consult_with_enkyklios(
    lexicon: &Lexicon,
    enkyklios: &mut Option<crate::enkyklios::KnowledgeBase>,
    input: &str,
) -> Option<Consulted> {
    if let Some(answer) = lexi::answer::computed(input) {
        return Some(Consulted { kind: Kind::Computed, answer });
    }

    if let Some(kb) = enkyklios {
        if let Some(consulted) = consult_dynamic_kb(kb, input) {
            return Some(consulted);
        }
    }

    if is_social(input) {
        return None;
    }

    lexi::answer::answer(lexicon, input).map(|answer| Consulted {
        kind: Kind::LookedUp,
        answer,
    })
}

/// Backwards-compatible alias for callers that still use the old name.
pub fn consult_with_zoology(
    lexicon: &Lexicon,
    enkyklios: &mut Option<crate::enkyklios::KnowledgeBase>,
    input: &str,
) -> Option<Consulted> {
    consult_with_enkyklios(lexicon, enkyklios, input)
}

fn consult_dynamic_kb(
    kb: &mut crate::enkyklios::KnowledgeBase,
    input: &str,
) -> Option<Consulted> {
    let words = normalize_words(input);
    if words.is_empty() {
        return None;
    }

    let predicates = kb.predicates().to_vec();
    let (subject, relation_words) = extract_question_parts(&words)?;
    let relation = relation_words.join("_");

    let candidates = predicates.iter().filter(|p| {
        p.name
            .split('_')
            .any(|part| relation_words.iter().any(|w| w == part))
            || p.name.contains(&relation)
            || relation_words.iter().any(|w| p.name.contains(w))
    });

    let subject_atom = subject.replace(' ', "_");
    for predicate in candidates {
        let query = match predicate.arity {
            1 => format!("{}({}).", predicate.name, subject_atom),
            2 => format!("{}({}, true).", predicate.name, subject_atom),
            _ => continue,
        };

        if predicate.arity == 2 {
            if let Ok(bindings) = kb.query_all(&format!("{}({}, V).", predicate.name, subject_atom)) {
                if let Some(binding) = bindings.first().and_then(|b| b.get("V")) {
                    let value = lexicon_enkyklios::term_to_display(binding);
                    return Some(Consulted {
                        kind: Kind::LookedUp,
                        answer: format!("{}: {} = {}", subject.replace('_', " "), predicate.name, value),
                    });
                }
            }
        }

        if kb.query_succeeds(&query).ok()? {
            return Some(Consulted {
                kind: Kind::LookedUp,
                answer: format!("{}: {} is true.", subject.replace('_', " "), predicate.name),
            });
        }
    }

    None
}

fn normalize_words(input: &str) -> Vec<String> {
    input
        .trim()
        .trim_end_matches(['?', '.', '!'])
        .to_lowercase()
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn extract_question_parts(words: &[String]) -> Option<(String, Vec<String>)> {
    if words.len() < 3 {
        return None;
    }

    // "How much does a blue whale weigh" / "How heavy is a blue whale"
    if words.first().map(String::as_str) == Some("how") {
        if let Some(does) = words.iter().position(|w| w == "does") {
            if does + 2 < words.len() {
                let subject_start = does + 1;
                let relation = words[subject_start..].to_vec();
                if let Some(first_relation) = relation.iter().position(|w| w == "weigh" || w == "weight" || w == "heavy") {
                    let subject = relation[..first_relation].join(" ");
                    let relation_words = vec![relation[first_relation].clone()];
                    return subject_after_article(subject, relation_words);
                }
            }
        }
        if let Some(is) = words.iter().position(|w| w == "is") {
            if is > 1 && is + 1 < words.len() {
                let subject = words[is + 1..].join(" ");
                let relation = words[1..is].to_vec();
                return subject_after_article(subject, relation);
            }
        }
    }

    // "What is the weight of a blue whale"
    if words.first().map(String::as_str) == Some("what") {
        if let Some(of) = words.iter().position(|w| w == "of") {
            if of > 1 && of + 1 < words.len() {
                let relation = words[1..of].iter().filter(|w| *w != "is" && *w != "the").cloned().collect();
                let subject = words[of + 1..].join(" ");
                return subject_after_article(subject, relation);
            }
        }
    }

    // "Is a lion dangerous" / "Is a tiger a carnivore"
    if words.first().map(String::as_str) == Some("is") || words.first().map(String::as_str) == Some("are") {
        let mut rest = words[1..].to_vec();
        while matches!(rest.first().map(String::as_str), Some("a" | "an" | "the")) {
            rest.remove(0);
        }
        if rest.len() >= 2 {
            let split = rest.iter().position(|w| w == "a" || w == "an").unwrap_or(rest.len() - 1);
            let subject = rest[..split].join(" ");
            let relation = rest[split..].iter().filter(|w| *w != "a" && *w != "an" && *w != "the").cloned().collect();
            return Some((subject, relation));
        }
    }

    None
}

fn subject_after_article(subject: String, relation: Vec<String>) -> Option<(String, Vec<String>)> {
    let subject = subject
        .strip_prefix("a ")
        .or_else(|| subject.strip_prefix("an "))
        .or_else(|| subject.strip_prefix("the "))
        .unwrap_or(&subject)
        .trim()
        .to_owned();
    if subject.is_empty() || relation.is_empty() {
        None
    } else {
        Some((subject, relation))
    }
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