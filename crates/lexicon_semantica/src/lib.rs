//! Shared, engine-independent representations. A transfer states a change,
//! never an initial balance. The caller supplies English noun normalization.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Give,
    Lend,
    Send,
}

impl Action {
    pub fn lemma(self) -> &'static str {
        match self {
            Self::Give => "give",
            Self::Lend => "lend",
            Self::Send => "send",
        }
    }
    pub fn past(self) -> &'static str {
        match self {
            Self::Give => "gave",
            Self::Lend => "lent",
            Self::Send => "sent",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tense {
    Past,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Active,
    Passive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub actor: String,
    pub action: Action,
    pub recipient: String,
    pub object: String,
    pub surface: String,
    quantity: i64,
    pub tense: Tense,
    pub voice: Voice,
    /// Initially verbatim. The host may resolve references using its lexicon.
    pub reason: Option<String>,
}

pub fn number(word: &str) -> Option<i64> {
    const SMALL: &[&str] = &[
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    word.parse()
        .ok()
        .or_else(|| SMALL.iter().position(|s| *s == word).map(|n| n as i64))
}

fn named(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
        && word.chars().all(char::is_alphabetic)
        && !matches!(
            word.to_lowercase().as_str(),
            "he" | "she"
                | "they"
                | "it"
                | "we"
                | "i"
                | "you"
                | "who"
                | "what"
                | "someone"
                | "nobody"
                | "everyone"
                | "never"
                | "no"
                | "none"
                | "where"
                | "when"
                | "why"
        )
}

impl Transfer {
    pub fn quantity(&self) -> i64 {
        self.quantity
    }

    /// Changes in possession, distinct from permanent ownership or a known total.
    pub fn possession_changes(&self) -> [(&str, i64); 2] {
        [
            (&self.actor, -self.quantity),
            (&self.recipient, self.quantity),
        ]
    }

    /// Accept only complete affirmative frames with named participants.
    pub fn parse(raw: &str, singular: impl FnOnce(&str) -> String) -> Option<Self> {
        let text = raw.trim().trim_end_matches(['.', '!']);
        if text.len() > 512 || text.contains(['?', '.', '!', ';', '"', '\n']) {
            return None;
        }
        let (main, reason) = match text.split_once(" because ") {
            Some((main, cause)) if !cause.trim().is_empty() => (main, Some(cause.to_owned())),
            Some(_) => return None,
            None => (text, None),
        };
        let words: Vec<_> = main.split_whitespace().collect();
        let (actor, verb, recipient, count, item, voice) = match words.as_slice() {
            [a, v, r, n, u] | [a, v, n, u, "to", r] => (*a, *v, *r, *n, *u, Voice::Active),
            [n, u, "was" | "were", v, "to", r, "by", a] | [r, "was", v, n, u, "by", a] => {
                (*a, *v, *r, *n, *u, Voice::Passive)
            }
            _ => return None,
        };
        let action = match (voice, verb) {
            (Voice::Active, "gave") | (Voice::Passive, "given") => Action::Give,
            (_, "lent") => Action::Lend,
            (_, "sent") => Action::Send,
            _ => return None,
        };
        let quantity = number(&count.to_lowercase())?;
        if quantity <= 0
            || !named(actor)
            || !named(recipient)
            || actor.eq_ignore_ascii_case(recipient)
            || !item.chars().all(char::is_alphabetic)
            || number(item).is_some()
            || matches!(
                item,
                "more" | "less" | "each" | "of" | "to" | "back" | "away" | "yesterday" | "today"
            )
        {
            return None;
        }
        let surface = item.to_lowercase();
        Some(Self {
            actor: actor.into(),
            action,
            recipient: recipient.into(),
            object: singular(&surface),
            surface,
            quantity,
            tense: Tense::Past,
            voice,
            reason,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Option<Transfer> {
        Transfer::parse(s, |w| w.trim_end_matches('s').into())
    }
    #[test]
    fn equivalent_roles() {
        let a = parse("Sarah gave Tom three apples because he was hungry.").unwrap();
        assert_eq!(a.reason.as_deref(), Some("he was hungry"));
        assert_eq!(a.object, "apple");
        assert_eq!(a.quantity, 3);
        assert_eq!(a.possession_changes(), [("Sarah", -3), ("Tom", 3)]);
        assert_eq!(a.tense, Tense::Past);
        for s in [
            "Sarah gave 3 apples to Tom",
            "Three apples were given to Tom by Sarah",
            "Tom was given 3 apples by Sarah",
        ] {
            let b = parse(s).unwrap();
            assert_eq!(
                b,
                Transfer {
                    voice: b.voice,
                    reason: None,
                    ..a.clone()
                }
            );
        }
    }
    #[test]
    fn preserve_action_and_direction() {
        for (active, passive, action) in [
            (
                "Nina lent Ali two books",
                "Two books were lent to Ali by Nina",
                Action::Lend,
            ),
            (
                "Nina sent two books to Ali",
                "Ali was sent 2 books by Nina",
                Action::Send,
            ),
        ] {
            let a = parse(active).unwrap();
            let b = parse(passive).unwrap();
            assert_eq!(a.action, action);
            assert_eq!(a.voice, Voice::Active);
            assert_eq!(b.voice, Voice::Passive);
            assert_eq!(a.possession_changes(), [("Nina", -2), ("Ali", 2)]);
            assert_eq!(
                a,
                Transfer {
                    voice: Voice::Active,
                    ..b
                }
            );
        }
    }

    #[test]
    fn reject_uncertain_or_incomplete_transfers() {
        for s in [
            "She gave Tom 3 apples.",
            "Sarah gave Tom 3 apples?",
            "Sarah never gave Tom 3 apples.",
            "Sarah gave Tom -1 apples.",
            "Sarah gave Tom 3 more.",
            "Sarah gave Tom 9223372036854775808 apples.",
            "If Sarah gave Tom 3 apples.",
            "Sarah gave Tom 3 apples and pears.",
        ] {
            assert!(parse(s).is_none(), "{s}");
        }
    }
}

/// A single physical consequence of a narrated event. Custody describes
/// possession only. It makes no claim about ownership or the person's location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpatialChange<'a> {
    Placed { relation: &'a str, target: &'a str },
    HeldBy(&'a str),
    Unknown,
}
