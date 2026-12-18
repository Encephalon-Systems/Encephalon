//! Lexi decides the dialogue act and owns all state. Lingua receives only
//! the relevant slots. Reject changes to participants, polarity or question.

use lexicon_grammaticae::Validator;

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

/// Try the learned route first. Retain the other path if it declines.
fn generate_read(
    _prompt: &str,
    _validator: &Validator,
    _kind_of: &dyn Fn(&str) -> Option<String>,
) -> Option<(String, Option<String>)> {
    #[cfg(feature = "lingua")]
    {
        let model = crate::lingua::model()?;
        let requested = model.requests_reader(_prompt);
        let direct = || model.reply(_prompt).map(|reply| (reply, None));
        let assisted = || {
            let reading = super::lingua_read::read(_prompt, model.vocabulary(), _validator.lexicon, _kind_of).ok()?;
            if reading.steps.is_empty() {
                return None;
            }
            let reply = model.reply_with(&reading.text, &|w| reading.activities.iter().any(|a| a == w))?;
            let reason = if requested { "Lingua requested engine help" } else { "Lingua declined the original wording" };
            Some((reply, Some(format!("{reason}. I read “{}” as “{}” — {}. ", _prompt.trim(), reading.text, reading.steps.join("; ")))))
        };
        if requested { assisted().or_else(direct) } else { direct().or_else(assisted) }
    }
    #[cfg(not(feature = "lingua"))]
    {
        None
    }
}

/// The replies that mean the rules found nothing to SAY: the grammar-only
/// acknowledgements, and the neutral "tell me more" a first-person remark gets
/// when no reflection fits ("I tried rowing today").
fn is_silence(reply: &str) -> bool {
    super::is_last_resort(reply) || reply == "Tell me more about that."
}

/// THE HYBRID SEAM. The rules answer first; only when they had nothing to
/// say does Lingua phrase the reply. Lexi still decides: `Model::reply`
/// refuses unknown words, rejects a reply that drops or swaps a name or an
/// activity, and rejects one that flips a dislike into enthusiasm, so the
/// model can change the WORDING of a turn but never what it is about.
///
/// The second check is the grammar engine: every sentence of the reply must
/// validate, or the rules' fallback stands. That became possible only once the
/// engine stopped rejecting ordinary small talk (patterns/social_questions.rs
/// in the engine); before it, 11 of Lingua's 16 replies failed.
///
/// Returns the reply to use and, when Lingua wrote it, the explanation "why?"
/// gives — a model's sentence is never passed off as a rule's.
pub(super) fn phrase(
    input: &str,
    rules: String,
    validator: &Validator,
    kind_of: &dyn Fn(&str) -> Option<String>,
) -> (String, Option<String>) {
    if !is_silence(&rules) {
        return (rules, None);
    }
    match generate_read(input, validator, kind_of).filter(|(reply, _)| grammatical(validator, reply)) {
        Some((reply, reading)) => {
            let why = format!(
                "My rules had nothing to say to that, so Lingua, my small language model, phrased the reply. \
                 {}I checked that it keeps your names, activities and yes-or-no, and my grammar engine \
                 accepted every sentence of it; my fallback was “{rules}”",
                reading.unwrap_or_default()
            );
            (reply, Some(why))
        }
        None => (rules, None),
    }
}

/// Whether the engine accepts every sentence of `reply`.
fn grammatical(validator: &Validator, reply: &str) -> bool {
    let sentences = lexicon_grammaticae::utils::split_sentences(reply);
    !sentences.is_empty()
        && sentences.iter().all(|s| {
            matches!(validator.validate(s.trim()).result, lexicon_grammaticae::validator::ValidationResult::Valid)
        })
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
    #[cfg(feature = "lingua")]
    if activity(item) {
        if let Some(question) = crate::lingua::model().and_then(|m| m.alternative_question()) {
            return question.into();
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
        .strip_prefix("I went out ")
        .or_else(|| text.strip_prefix("I went "))
        .or_else(|| text.strip_prefix("I tried "))
        .and_then(|s| s.split_once(" with "))
        .or_else(|| text.split_once(" and I went out ").or_else(|| text.split_once(" and I went ")).or_else(|| text.split_once(" and I tried ")).map(|(p, v)| (v, p)))?;
    if !name(person) || !activity(verb) {
        return None;
    }
    Some((person.into(), verb.into()))
}

pub(super) fn outing_question(person: &str, verb: &str) -> String {
    let fallback = format!("How was {verb} with {person}?");
    #[cfg(feature = "lingua")]
    if name(person) && activity(verb) {
        if let Some(word) = crate::lingua::model().and_then(|model| model.shared_activity_verb()) {
            return format!("Did you and {person} {word} {verb}?");
        }
    }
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

#[cfg(test)]
mod tests {
    use super::grammatical;
    use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

    /// The second check on Lingua: every sentence must validate. Both
    /// directions, so a gate that always said yes (or no) fails.
    #[test]
    fn lingua_replies_are_judged_sentence_by_sentence() {
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        let v = Validator::new(&lex);
        assert!(grammatical(&v, "Nice to meet you, Ada. How often do you practice rowing?"));
        assert!(grammatical(&v, "Did you and Ada enjoy rowing?"));
        // One bad sentence sinks the reply, wherever it sits.
        assert!(!grammatical(&v, "Nice to meet you, Ada. How often does you practice rowing?"));
        assert!(!grammatical(&v, "Did you and Ada enjoyed rowing?"));
        assert!(!grammatical(&v, ""));
    }
}
