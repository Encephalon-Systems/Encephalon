//! Lexi decides the dialogue act and owns all state. Lingua receives only
//! the relevant slots. Reject changes to participants, polarity or question.
pub(super) fn activity(word: &str) -> bool {
    include_str!("../../../../experiments/lingua/activities.txt")
        .split_whitespace()
        .any(|w| w == word)
}

fn generate(_prompt: &str) -> Option<String> {
    #[cfg(feature = "lingua")]
    {
        crate::lingua::model()?.reply(_prompt)
    }
    #[cfg(not(feature = "lingua"))]
    {
        None
    }
}

pub(super) fn interest(item: &str, name: Option<&str>) -> String {
    let plain = format!("What do you like about {item}?");
    if !activity(item) {
        return plain;
    }
    #[cfg(feature = "lingua")]
    if let Some(verb) = crate::lingua::model().and_then(|m| m.interest_verb(name.is_some())) {
        let address = name.map(|n| format!(", {n}")).unwrap_or_default();
        return format!("What do you {verb} about {item}{address}?");
    }
    #[cfg(not(feature = "lingua"))]
    let _ = name;
    plain
}

pub(super) fn alternative(item: &str) -> String {
    if activity(item) {
        if let Some(reply) = generate(&format!("I dislike {item}.")) {
            if matches!(
                reply.as_str(),
                "What would you rather do?" | "What do you prefer?"
            ) {
                return reply;
            }
        }
    }
    format!("What would you prefer instead of {item}?")
}

fn name(s: &str) -> bool {
    s.starts_with(char::is_uppercase)
        && s.len() <= 40
        && s.chars().all(char::is_alphabetic)
        && !matches!(s, "We" | "He" | "She" | "It" | "They" | "You" | "I")
}

pub(super) fn outing(raw: &str) -> Option<(String, String)> {
    let text = raw.trim_end_matches(['.', '!']);
    let (verb, person) = text
        .strip_prefix("I went ")
        .and_then(|s| s.split_once(" with "))
        .or_else(|| text.split_once(" and I went ").map(|(p, v)| (v, p)))?;
    if !name(person) || !activity(verb) {
        return None;
    }
    Some((person.into(), verb.into()))
}

pub(super) fn outing_question(person: &str, verb: &str) -> String {
    let fallback = format!("How was {verb} with {person}?");
    let Some(reply) = generate(&format!("I went {verb} with {person}.")) else {
        return fallback;
    };
    if reply == format!("Did you and {person} enjoy {verb}?") {
        reply
    } else {
        fallback
    }
}

/// Bind the question to explicit facts before sending a single canonical
/// statement to Lingua. Never infer an activity from recency alone.
#[derive(Debug, PartialEq)]
pub(super) enum Reading<'a> {
    Unique(&'a str, String, &'a str),
    Ambiguous,
}

pub(super) fn reading_slots(raw: &str) -> Option<Reading<'_>> {
    let (setup, question) = raw.rsplit_once(". ")?;
    let q = super::normalize(question);
    let q = [
        "could you tell me ",
        "can you tell me ",
        "do you know ",
        "please tell me ",
    ]
    .iter()
    .find_map(|prefix| q.strip_prefix(prefix))
    .unwrap_or(&q);
    let mut selected = None;
    for fact in setup.split(". ") {
        let (person, item) = fact.split_once(" likes ").or_else(|| {
            let (item, owner) = fact.split_once(" is ")?;
            Some((
                owner
                    .strip_suffix("'s favorite sport")
                    .or_else(|| owner.strip_suffix("'s favourite sport"))?,
                item,
            ))
        })?;
        let item = item.to_lowercase();
        if !name(person) || !activity(&item) {
            return None;
        }
        let who = person.to_lowercase();
        if q == "who likes it"
            || q == format!("who likes {item}")
            || q == format!("what does {who} like")
            || q == format!("what {who} likes")
            || q == format!("which activity does {who} like")
        {
            selected = Some(match selected {
                None => Reading::Unique(person, item, fact),
                Some(Reading::Unique(p, ref a, _)) if p == person && a == &item => {
                    Reading::Unique(person, item, fact)
                }
                _ => Reading::Ambiguous,
            });
        }
    }
    selected
}

pub(super) fn reading(raw: &str) -> Option<(String, String)> {
    let Reading::Unique(person, item, fact) = reading_slots(raw)? else {
        return Some((
            "More than one statement fits. Which person or activity do you mean?".into(),
            "I found multiple matching statements in the passage.".into(),
        ));
    };
    let expected = format!("{person} likes {item}.");
    let answer = generate(&format!("{expected} Who likes it?"))
        .filter(|r| r == &expected)
        .unwrap_or_else(|| format!("According to the passage, {expected}"));
    Some((answer, format!("The passage says “{fact}.”")))
}
