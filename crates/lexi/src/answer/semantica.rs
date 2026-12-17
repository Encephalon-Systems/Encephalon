//! English bindings for shared Semantica frames. Keep grammar and question
//! patterns here; the frame itself has no dependency on Lexi or its profile.
use super::Validator;
use lexicon_grammaticae::lexicon::gender::{Gender, gender_of};
use lexicon_semantica::Transfer;

pub(super) fn transfer(raw: &str, v: &Validator) -> Option<Transfer> {
    let rewritten = lexicon_grammaticae::rephrase::trailing_reason(raw);
    let mut frame = Transfer::parse(rewritten.as_deref().unwrap_or(raw), |noun| {
        v.lexicon.singular_of(noun)
    })?;
    // Resolve a causal pronoun only if both names have known, distinct readings.
    if let Some((pronoun, rest)) = frame.reason.as_deref().and_then(|s| s.split_once(' ')) {
        let actor = gender_of(&frame.actor.to_lowercase());
        let recipient = gender_of(&frame.recipient.to_lowercase());
        if actor.is_some()
            && recipient.is_some()
            && actor != recipient
            && matches!(pronoun, "he" | "she")
        {
            let target = if pronoun == "he" {
                Gender::Male
            } else {
                Gender::Female
            };
            let name = if actor == Some(target) {
                &frame.actor
            } else {
                &frame.recipient
            };
            frame.reason = Some(format!("{name} {rest}"));
        }
    }
    Some(frame)
}

/// A question about how much changed hands, distinct from a balance.
pub(super) struct Amount<'a> {
    actor: Option<&'a str>,
    recipient: Option<&'a str>,
    verb: Option<&'a str>,
    object: String,
    place: Option<&'a str>,
    time: Option<&'a str>,
}

impl<'a> Amount<'a> {
    pub(super) fn parse(q: &'a str, v: &Validator) -> Option<Self> {
        let q = q.strip_prefix("how many ")?;
        let (item, body) = q.split_once(" did ").or_else(|| q.split_once(' '))?;
        let (body, place, time) = lexicon_semantica::split_context(body);
        let words = body.split_whitespace().collect::<Vec<_>>();
        let (actor, recipient, verb) = match words.as_slice() {
            [r, "borrow" | "borrowed"] => (None, Some(*r), Some("lend")),
            [r, "borrow" | "borrowed", "from", a] => (Some(*a), Some(*r), Some("lend")),
            [a, "lent", r] => (Some(*a), Some(*r), Some("lend")),
            [a, "gave" | "gifted", r] => (Some(*a), Some(*r), Some("give")),
            [a, "sent", r] => (Some(*a), Some(*r), Some("send")),
            [r, "got" | "received"] => (None, Some(*r), None),
            [r, "got" | "received", "from", a] => (Some(*a), Some(*r), None),
            [r, "receive" | "get"] => (None, Some(*r), None),
            [r, "receive" | "get", "from", a] => (Some(*a), Some(*r), None),
            [a, verb @ ("give" | "send" | "lend")] => (Some(*a), None, Some(*verb)),
            [a, verb @ ("give" | "send" | "lend"), r]
            | [a, verb @ ("give" | "send" | "lend"), "to", r] => (Some(*a), Some(*r), Some(*verb)),
            _ => return None,
        };
        Some(Self {
            place,
            time,
            actor,
            recipient,
            verb,
            object: v.lexicon.singular_of(item),
        })
    }

    pub(super) fn context_matches(&self, place: Option<&str>, time: Option<&str>) -> bool {
        self.place
            .is_none_or(|p| place.is_some_and(|v| v.eq_ignore_ascii_case(p)))
            && self
                .time
                .is_none_or(|t| time.is_some_and(|v| v.eq_ignore_ascii_case(t)))
    }

    pub(super) fn matches(&self, actor: &str, recipient: &str, verb: &str, object: &str) -> bool {
        self.actor.is_none_or(|a| actor.eq_ignore_ascii_case(a))
            && self
                .recipient
                .is_none_or(|r| recipient.eq_ignore_ascii_case(r))
            && self.verb.is_none_or(|v| v == verb)
            && self.object == object
    }
}
