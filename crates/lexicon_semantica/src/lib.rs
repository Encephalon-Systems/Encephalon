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
    pub place: Option<String>,
    pub time: Option<String>,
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

pub fn named(word: &str) -> bool {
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

pub const TIMES: &[&str] = &[
    "yesterday",
    "today",
    "tonight",
    "last night",
    "last week",
    "this morning",
    "this afternoon",
    "this evening",
    "last month",
    "on monday",
    "on tuesday",
    "on wednesday",
    "on thursday",
    "on friday",
    "on saturday",
    "on sunday",
];

/// Shared suffix grammar for statements and questions. Preserve the
/// preposition so "near the school" cannot match "at the school".
pub fn split_context(text: &str) -> (&str, Option<&str>, Option<&str>) {
    let lower = text.to_ascii_lowercase();
    let time = TIMES.iter().find_map(|&label| {
        let prefix = lower.strip_suffix(label)?.strip_suffix(' ')?;
        Some(&text[prefix.len() + 1..])
    });
    let body = time.map_or(text, |t| &text[..text.len() - t.len() - 1]);
    for marker in [" at ", " in ", " near "] {
        if let Some((core, site)) = body.rsplit_once(marker) {
            let noun = site.strip_prefix("the ").unwrap_or(site);
            if !noun.is_empty()
                && noun.chars().all(char::is_alphabetic)
                && !matches!(
                    noun,
                    "all"
                        | "total"
                        | "half"
                        | "case"
                        | "fact"
                        | "secret"
                        | "return"
                        | "advance"
                        | "least"
                        | "most"
                )
            {
                return (core, Some(&body[core.len() + 1..]), time);
            }
        }
    }
    (body, None, time)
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
        let (main, place, time) = split_context(main);
        let words: Vec<_> = main.split_whitespace().collect();
        let (actor, verb, recipient, count, item, voice) = match words.as_slice() {
            // A borrower is the recipient. Keep the loan distinct from a gift.
            [r, "borrowed", n, u, "from", a] => (*a, "lent", *r, *n, *u, Voice::Active),
            [a, v, r, n, u] | [a, v, n, u, "to", r] => (*a, *v, *r, *n, *u, Voice::Active),
            [n, u, "was" | "were", v, "to", r, "by", a] | [r, "was", v, n, u, "by", a] => {
                (*a, *v, *r, *n, *u, Voice::Passive)
            }
            _ => return None,
        };
        let action = match (voice, verb) {
            (Voice::Active, "gave" | "gifted") | (Voice::Passive, "given" | "gifted") => {
                Action::Give
            }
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
            place: place.map(str::to_owned),
            time: time.map(str::to_owned),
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

/// A quantity relative to a stated holding. Division is deferred to Logos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Portion {
    Count(i64),
    UnitFraction(i64),
}

impl Portion {
    pub fn parse(phrase: &str) -> Option<Self> {
        match phrase.strip_suffix(" of them").unwrap_or(phrase) {
            "half" | "one half" | "1/2" => Some(Self::UnitFraction(2)),
            "a third" | "one third" | "1/3" => Some(Self::UnitFraction(3)),
            "a quarter" | "one quarter" | "1/4" => Some(Self::UnitFraction(4)),
            s => number(s).filter(|&n| n > 0).map(Self::Count),
        }
    }
}
pub mod passage;

/// Passage-local candidates. Unknown attributes remain compatible.
/// Never pick one of several people solely because they were mentioned last.
#[derive(Clone, Debug, Default)]
pub struct Referents(Vec<String>);
impl Referents {
    pub fn mention(&mut self, name: &str) {
        if !self.0.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            self.0.push(name.into());
        }
    }
    pub fn unique(&self, compatible: impl Fn(&str) -> bool) -> Option<&str> {
        let mut candidates = self.0.iter().filter(|n| compatible(n));
        let first = candidates.next()?;
        candidates.next().is_none().then_some(first)
    }
}

/// An apposition proposes a category. A use alone is weaker evidence
/// and should prompt a question before assigning any category.
pub fn noun_clue(line: &str) -> Option<(&str, Option<&str>)> {
    let rest = ["i saw ", "i found ", "i bought ", "i used ", "i borrowed "]
        .iter()
        .find_map(|p| line.strip_prefix(p))?;
    let rest = rest
        .strip_prefix("a ")
        .or_else(|| rest.strip_prefix("an "))?;
    let (noun, kind) = if let Some((noun, gloss)) = rest.split_once(", ") {
        let kind = ["a kind of ", "a type of ", "a ", "an "]
            .iter()
            .find_map(|p| gloss.strip_prefix(p))?;
        if !(1..=4).contains(&kind.split_whitespace().count())
            || kind.len() > 60
            || kind == noun
            || kind.split_whitespace().any(|w| {
                !w.chars().all(char::is_alphabetic)
                    || matches!(
                        w,
                        "not"
                            | "or"
                            | "maybe"
                            | "and"
                            | "that"
                            | "with"
                            | "which"
                            | "if"
                            | "but"
                            | "perhaps"
                    )
            })
        {
            return None;
        }
        (noun, Some(kind))
    } else {
        let (noun, purpose) = rest.split_once(" to ")?;
        if purpose.is_empty() || !purpose.chars().all(|c| c.is_alphabetic() || c == ' ') {
            return None;
        }
        (noun, None)
    };
    (noun.len() <= 40 && !noun.is_empty() && noun.chars().all(char::is_alphabetic))
        .then_some((noun, kind))
}
