//! Keep the latest subject of each activity within this conversation.
//! Only a short affirmative first-person statement can introduce a subject.
use super::{Context, normalize};

fn statement(input: &str) -> Option<(&'static str, String)> {
    let text = input.trim().trim_end_matches(['.', '!']).replace('’', "'");
    let mut phrase = text.as_str();
    for time in [
        "today",
        "yesterday",
        "this morning",
        "last night",
        "recently",
    ] {
        let lower = phrase.to_ascii_lowercase();
        if lower.starts_with(&format!("{time} ")) || lower.starts_with(&format!("{time}, ")) {
            phrase = phrase[time.len()..].trim_start_matches(',').trim_start();
        } else if lower.ends_with(&format!(" {time}")) {
            phrase = phrase[..phrase.len() - time.len()].trim_end();
        }
    }
    let lower = phrase.to_ascii_lowercase();
    let (rest, progressive) = [
        ("i have been ", true),
        ("i've been ", true),
        ("i am ", true),
        ("i'm ", true),
        ("i was ", true),
        ("i have ", false),
        ("i've ", false),
        ("i ", false),
    ]
    .into_iter()
    .find_map(|(prefix, tense)| Some((lower.strip_prefix(prefix)?, tense)))?;
    let rest = rest.strip_prefix("just ").unwrap_or(rest);
    let (activity, subject) = [
        ("read about ", "read", false),
        ("reading about ", "read", true),
        ("learned about ", "learn", false),
        ("learnt about ", "learn", false),
        ("learning about ", "learn", true),
        ("studied ", "study", false),
        ("studying ", "study", true),
    ]
    .into_iter()
    .filter(|(_, _, tense)| *tense == progressive)
    .find_map(|(prefix, key, _)| Some((key, rest.strip_prefix(prefix)?)))?;
    let words: Vec<_> = subject.split_whitespace().collect();
    if !(1..=7).contains(&words.len())
        || subject.len() > 90
        || words.iter().any(|w| {
            !w.chars().all(char::is_alphabetic)
                || matches!(
                    *w,
                    "no" | "nothing"
                        | "never"
                        | "not"
                        | "it"
                        | "that"
                        | "this"
                        | "them"
                        | "something"
                        | "anything"
                        | "but"
                        | "because"
                        | "if"
                        | "then"
                        | "i"
                        | "you"
                        | "instead"
                )
        })
        || matches!(
            *words.last()?,
            "a" | "an" | "the" | "and" | "or" | "of" | "about" | "to" | "in"
        )
    {
        return None;
    }
    Some((
        activity,
        phrase[phrase.len() - subject.len()..].trim().to_owned(),
    ))
}

pub(super) fn respond(ctx: &mut Context, input: &str, rules: &str) -> Option<(String, String)> {
    let query = normalize(input);
    let key = match query.as_str() {
        "what did i read about" | "what was i reading about" => Some("read"),
        "what did i study" | "what was i studying" => Some("study"),
        "what did i learn about" | "what was i learning about" => Some("learn"),
        _ => None,
    };
    if let Some(key) = key {
        let subject = ctx.recent_subjects.get(key)?.clone();
        ctx.set_topic(subject.clone());
        let activity = match key {
            "study" => "studying",
            "read" => "reading about",
            _ => "learning about",
        };
        return Some((
            format!("You mentioned {activity} {subject}."),
            "You mentioned that subject earlier in this conversation.".into(),
        ));
    }
    if !(super::is_last_resort(rules)
        || rules == "Tell me more about that."
        || rules == "I follow, though some words are unfamiliar."
        || rules.starts_with("Hmm — that doesn't parse")
        || rules.starts_with("Noted: you studied "))
    {
        return None;
    }
    let (key, subject) = statement(input)?;
    ctx.recent_subjects.insert(key, subject.clone());
    ctx.set_topic(subject.clone());
    #[cfg(feature = "lingua")]
    {
        let (prefix, verb) = match key {
            "read" => ("i read about", "read"),
            "study" => ("i studied", "learn"),
            _ => ("i learned about", "learn"),
        };
        if let Some(question) = crate::lingua::model()
            .and_then(|m| m.subject_question(prefix))
            .filter(|s| *s == format!("what did you {verb} ?"))
        {
            let mut stem = question.trim_end_matches(" ?").to_owned();
            stem[..1].make_ascii_uppercase();
            return Some((
                format!("{stem} about {subject}?"),
                format!(
                    "Lingua supplied the follow-up question. I kept “{subject}” from your message."
                ),
            ));
        }
    }
    Some((
        format!("What stood out to you about {subject}?"),
        "I used the subject you just mentioned.".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserve_qualifiers_and_reject_non_subjects() {
        for input in [
            "I didn't study music.",
            "I studied nothing.",
            "I read about it.",
            "I read about the.",
            "I learned about birds?",
            "I reading about fish.",
            "I studied maps but not history.",
            "I read about stars. I went home.",
        ] {
            assert!(statement(input).is_none(), "{input}");
        }
        assert_eq!(
            statement("I've just read about the Great Lakes today.")
                .unwrap()
                .1,
            "the Great Lakes"
        );
    }
}
