use super::{Event, Events};

fn person(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
        && word.chars().all(char::is_alphabetic)
        && !matches!(
            word,
            "I" | "You" | "He" | "She" | "They" | "It" | "We" | "Who" | "What"
        )
}

impl Event {
    // Narrow frames for unfamiliar names and direct placement. Ordinary
    // clauses with dates, reasons or modifiers stay with the role parser.
    pub(super) fn movement(raw: &str, last: Option<&Self>) -> Option<Self> {
        let raw = raw.trim().trim_end_matches(['.', '!']);
        if raw.len() > 256 {
            return None;
        }
        let words: Vec<_> = raw
            .strip_prefix("Then ")
            .unwrap_or(raw)
            .split_whitespace()
            .collect();
        if !person(words.first()?) {
            return None;
        }
        let actor = words[0];
        if let [
            _,
            verb @ ("put" | "placed" | "left" | "moved"),
            "it",
            prep @ ("in" | "on" | "inside" | "under" | "at" | "to"),
            "the",
            location,
        ] = words.as_slice()
        {
            let prior = last?;
            if (*prep == "to" && *verb != "moved") || !location.chars().all(char::is_alphabetic) {
                return None;
            }
            return Some(Self {
                actor: actor.into(),
                verb: (*verb).into(),
                base: "put".into(),
                recipient: None,
                item: prior.item.clone(),
                modifiers: prior.modifiers.clone(),
                day: None,
                time: None,
                place: Some(format!(
                    "{} the {location}",
                    if *prep == "to" { "at" } else { prep }
                )),
                reason: None,
            });
        }
        let (verb, base, object, to, place) = match words.as_slice() {
            [
                _,
                verb @ ("handed" | "passed" | "gave"),
                to,
                "a" | "an" | "the",
                item,
            ]
            | [
                _,
                verb @ ("handed" | "passed" | "gave"),
                "a" | "an" | "the",
                item,
                "to",
                to,
            ] if person(to) => (*verb, "give", *item, Some((*to).to_owned()), None),
            [_, "gave" | "handed" | "passed", "it", "back"] | [_, "returned", "it"] => {
                let prior = last?;
                if !matches!(prior.base.as_str(), "give" | "lend")
                    || !prior.recipient.as_ref()?.eq_ignore_ascii_case(actor)
                {
                    return None;
                }
                return Some(Self {
                    actor: actor.into(),
                    verb: "gave".into(),
                    base: "give".into(),
                    recipient: Some(prior.actor.clone()),
                    item: prior.item.clone(),
                    modifiers: prior.modifiers.clone(),
                    day: None,
                    time: None,
                    place: None,
                    reason: None,
                });
            }
            [
                _,
                verb @ ("put" | "placed" | "left"),
                "a" | "an" | "the",
                item,
                prep @ ("in" | "on" | "inside" | "under" | "at"),
                "the",
                location,
            ] if location.chars().all(char::is_alphabetic) => (
                *verb,
                "put",
                *item,
                None,
                Some(format!("{prep} the {location}")),
            ),
            _ => return None,
        };
        if !object.chars().all(char::is_alphabetic) {
            return None;
        }
        Some(Self {
            actor: actor.into(),
            verb: verb.into(),
            base: base.into(),
            recipient: to,
            item: object.to_lowercase(),
            modifiers: vec![],
            day: None,
            time: None,
            place,
            reason: None,
        })
    }
}

impl Events {
    // Resolve a return by role. Other actions with two possible actors need
    // clarification, even if the names suggest different genders.
    pub(super) fn pronoun_action(&mut self, raw: &str, s: &str) -> Option<String> {
        let pending = self.pending_actor.take();
        if raw.contains('?') {
            return None;
        }
        let last = self.records.get(self.focus?)?;
        if let Some((a, b, action)) = pending {
            if let Some(actor) = [a, b].into_iter().find(|name| name.to_lowercase() == s) {
                let event = Event::movement(&format!("{actor} {action}"), Some(last))?;
                return Some(self.record(event));
            }
        }
        let (subject, action) = s.trim_start_matches("then ").split_once(' ')?;
        if !matches!(subject, "he" | "she" | "they") {
            return None;
        }
        let returning = matches!(
            action,
            "gave it back" | "handed it back" | "passed it back" | "returned it"
        );
        let actor = if returning {
            last.recipient.as_ref()?
        } else {
            &last.actor
        };
        let event = Event::movement(&format!("{actor} {action}"), Some(last))?;
        if !returning {
            if let Some(other) = last.recipient.as_ref().filter(|r| *r != actor) {
                self.pending_actor = Some((actor.clone(), other.clone(), action.to_string()));
                return Some(format!("Do you mean {actor} or {other}?"));
            }
        }
        Some(self.record(event))
    }

    pub(super) fn whereabouts(&mut self, q: &str) -> Option<String> {
        let q = q.strip_suffix(" now").unwrap_or(q);
        let (holder, item) = q
            .strip_prefix("who has ")
            .map(|s| (true, s))
            .or_else(|| q.strip_prefix("where is ").map(|s| (false, s)))?;
        let item = item.strip_prefix("the ").unwrap_or(item);
        let key = if item == "it" {
            self.records.get(self.focus?)?.object()
        } else {
            item.into()
        };
        let mut ids: Vec<_> = self
            .records
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                matches!(
                    e.base.as_str(),
                    "give" | "lend" | "put" | "lose" | "hold" | "find" | "pick"
                ) && (e.item == key || e.object() == key)
            })
            .map(|(i, _)| i)
            .collect();
        self.chronological(&mut ids);
        let i = *ids.last()?;
        let event = &self.records[i];
        if ids
            .iter()
            .any(|&j| self.records[j].object() != event.object())
        {
            return Some(format!("Which {key} do you mean?"));
        }
        let reply = match (holder, event.base.as_str()) {
            (true, "give" | "lend") => {
                format!("{} has the {}.", event.recipient.as_ref()?, event.object())
            }
            (true, "hold" | "find" | "pick") => {
                format!("{} has the {}.", event.actor, event.object())
            }
            (false, "put") => format!("The {} is {}.", event.object(), event.place.as_ref()?),
            _ => return None,
        };
        self.focus = Some(i);
        Some(reply)
    }
}
