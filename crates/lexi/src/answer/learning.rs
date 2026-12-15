//! Clarify a missing noun. A suggestion is provisional until confirmed.
use super::Mind;
use crate::memory::{Fact, Relation};

#[derive(Clone, Debug)]
pub(super) enum Clarification {
    Unknown(String),
    Confirm(String, String),
}

impl Clarification {
    pub fn respond(self, raw: &str, mind: &mut Mind) -> Option<(String, Option<Self>)> {
        if raw.contains('?') {
            return None;
        }
        let q = super::normalize(raw);
        match self {
            Self::Unknown(noun) => {
                let kind = super::after(&q, &["it's a ", "it's an ", "it is a ", "it is an "])?;
                if kind == noun
                    || kind.len() > 60
                    || kind.split_whitespace().count() > 4
                    || !kind.chars().all(|c| c.is_alphabetic() || c == ' ')
                    || kind
                        .split_whitespace()
                        .any(|w| matches!(w, "not" | "and" | "or" | "if" | "maybe"))
                {
                    return None;
                }
                Some((
                    format!("Should I remember that {noun} is a type of {kind}?"),
                    Some(Self::Confirm(noun, kind.into())),
                ))
            }
            Self::Confirm(noun, kind) => match q.as_str() {
                "yes" | "yes please" | "correct" => {
                    mind.learn(Fact::new(&noun, Relation::IsA, &kind));
                    Some((
                        format!("I'll remember that {noun} is a type of {kind}."),
                        None,
                    ))
                }
                "no" | "no thanks" | "cancel" => {
                    Some(("Okay, I won't save that definition.".into(), None))
                }
                _ => None,
            },
        }
    }
}
