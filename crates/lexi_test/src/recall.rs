//! Reading the Postcard memory back as something TinyLlama can USE.
//!
//! Persisting the transcript was necessary and not sufficient. A real session
//! proved it: run 1 stored "My name is Joey.", run 2 loaded that exchange and
//! the model still answered "I do not have access to your personal
//! information." Replaying dialogue turns puts the fact in the context window
//! but buries it — a 1.1B model does not reliably infer "the user is called
//! Joey" from having once seen the user say so.
//!
//! So this translates. It reads the stored conversation, extracts the FACTS,
//! and renders them as an explicit block the prompt can state outright.
//! Telling a small model "The user's name is Joey." works where hoping it
//! notices does not.
//!
//! Extraction is deliberately shallow and pattern-based. A wrong fact asserted
//! confidently in the system prompt is worse than no fact, so this only takes
//! forms that are hard to misread, and only from what the USER said — never
//! from the model's own replies, which would let it hallucinate itself a
//! memory and then believe it.

use crate::store::Conversation;

/// A fact worth telling the model about, in the words it will be told.
#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    /// What is being remembered, e.g. "name".
    pub key: String,
    /// The sentence the prompt will state.
    pub statement: String,
}

/// Pull facts out of a stored conversation, newest first, deduplicated by key.
///
/// Newest-first-then-dedup is what makes a fact CORRECTABLE: say "My name is
/// Joey" and later "My name is Joseph", and only the later one survives.
pub fn facts(convo: &Conversation) -> Vec<Fact> {
    let mut out: Vec<Fact> = Vec::new();
    for turn in convo.turns.iter().rev() {
        if let Some(f) = fact_from(&turn.user) {
            if !out.iter().any(|existing| existing.key == f.key) {
                out.push(f);
            }
        }
    }
    out.reverse();
    out
}

/// One user utterance -> at most one fact.
fn fact_from(utterance: &str) -> Option<Fact> {
    let trimmed = utterance.trim().trim_end_matches(['.', '!', '?']).trim();
    let lower = trimmed.to_lowercase();

    // "my name is X" / "i am called X" / "call me X"
    for prefix in ["my name is ", "i am called ", "i'm called ", "call me "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let value = original_tail(trimmed, rest.len());
            let value = first_word(&value);
            if is_plausible_name(&value) {
                return Some(Fact {
                    key: "name".into(),
                    statement: format!("The user's name is {value}."),
                });
            }
        }
    }

    // "i like X" / "i love X" — a preference, stated as one.
    for prefix in ["i like ", "i love ", "i enjoy "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let value = original_tail(trimmed, rest.len());
            if !value.is_empty() && value.len() < 60 {
                return Some(Fact {
                    key: "likes".into(),
                    statement: format!("The user likes {value}."),
                });
            }
        }
    }

    // "i live in X" / "i work at X"
    for (prefix, key, verb) in [
        ("i live in ", "location", "lives in"),
        ("i work at ", "work", "works at"),
        ("i work on ", "work", "works on"),
    ] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let value = original_tail(trimmed, rest.len());
            if !value.is_empty() && value.len() < 60 {
                return Some(Fact {
                    key: key.into(),
                    statement: format!("The user {verb} {value}."),
                });
            }
        }
    }

    None
}

/// The last `n` characters of the ORIGINAL (un-lowercased) text, so "Joey"
/// keeps its capital. Lowercasing to match and then quoting the lowercase back
/// would tell the model the user is called "joey".
fn original_tail(original: &str, n: usize) -> String {
    let start = original.len().saturating_sub(n);
    original[start..].trim().to_string()
}

fn first_word(s: &str) -> String {
    s.split_whitespace().next().unwrap_or("").trim_matches(',').to_string()
}

/// Guard against storing a sentence as a name. "My name is not important"
/// should not produce "The user's name is not."
fn is_plausible_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 24
        && s.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'')
        && !matches!(
            s.to_lowercase().as_str(),
            "not" | "none" | "a" | "the" | "my" | "your" | "unimportant" | "irrelevant"
        )
}

/// Render facts as a block for the system prompt. Empty when there is nothing
/// to say — an empty "Known facts:" heading invites the model to invent some.
pub fn as_prompt_block(facts: &[Fact]) -> String {
    if facts.is_empty() {
        return String::new();
    }
    let mut b = String::from(" Known facts about the user:");
    for f in facts {
        b.push(' ');
        b.push_str(&f.statement);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Conversation;

    fn convo(pairs: &[(&str, &str)]) -> Conversation {
        let mut c = Conversation::default();
        for (u, a) in pairs {
            c.remember(u, a);
        }
        c
    }

    #[test]
    fn a_name_survives_into_a_statable_fact() {
        let c = convo(&[("My name is Joey.", "Hello.")]);
        let f = facts(&c);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].key, "name");
        // Capitalisation preserved: matching is lowercased, the VALUE is not.
        assert_eq!(f[0].statement, "The user's name is Joey.");
        assert!(as_prompt_block(&f).contains("The user's name is Joey."));
    }

    #[test]
    fn a_later_statement_corrects_an_earlier_one() {
        let c = convo(&[("My name is Joey.", "Hi."), ("My name is Joseph.", "Hi.")]);
        let f = facts(&c);
        assert_eq!(f.len(), 1, "one fact per key, not two: {f:?}");
        assert_eq!(f[0].statement, "The user's name is Joseph.");
    }

    #[test]
    fn only_the_user_is_believed() {
        // The model claiming a name must never become a remembered fact, or it
        // can hallucinate itself a memory and then act on it.
        let c = convo(&[("Hello.", "My name is John.")]);
        assert!(facts(&c).is_empty());
    }

    #[test]
    fn a_sentence_is_not_a_name() {
        for bad in ["My name is not important.", "My name is the best."] {
            let c = convo(&[(bad, "ok")]);
            assert!(facts(&c).is_empty(), "{bad:?} should not yield a name");
        }
    }

    #[test]
    fn preferences_and_places_are_kept_distinct() {
        let c = convo(&[("I like warm bread.", "ok"), ("I live in Boston.", "ok")]);
        let f = facts(&c);
        assert_eq!(f.len(), 2);
        let text = as_prompt_block(&f);
        assert!(text.contains("The user likes warm bread."), "{text}");
        assert!(text.contains("The user lives in Boston."), "{text}");
    }

    #[test]
    fn nothing_remembered_yields_no_block() {
        assert_eq!(as_prompt_block(&facts(&Conversation::default())), "");
    }
}
