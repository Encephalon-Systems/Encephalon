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
            verb @ ("handed" | "gave" | "passed"),
            "it",
            "to",
            recipient,
        ] = words.as_slice()
        {
            if !person(recipient) {
                return None;
            }
            let prior = last?;
            return Some(Self {
                actor: actor.into(),
                verb: (*verb).into(),
                base: "give".into(),
                recipient: Some((*recipient).into()),
                item: prior.item.clone(),
                modifiers: prior.modifiers.clone(),
                day: None,
                time: None,
                place: None,
                reason: None,
            });
        }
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
                verb @ ("put" | "placed" | "left" | "moved" | "took" | "carried"),
                "a" | "an" | "the" | "his" | "her" | "their",
                item,
                prep @ ("in" | "on" | "inside" | "under" | "at" | "to"),
                "the" | "his" | "her" | "their" | "a" | "an",
                location,
            ] if location.chars().all(char::is_alphabetic)
                && match *verb {
                    "took" | "carried" => *prep == "to",
                    "moved" => true,
                    _ => *prep != "to",
                } =>
            {
                (
                    *verb,
                    "put",
                    *item,
                    None,
                    Some(format!(
                        "{} the {location}",
                        if *prep == "to" { "at" } else { prep }
                    )),
                )
            }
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
        // Preserve the recipient's spelling in “She gave it to Sam”.
        let action = raw
            .trim()
            .strip_prefix("Then ")
            .or_else(|| raw.trim().strip_prefix("then "))
            .unwrap_or(raw.trim())
            .split_once(' ')?
            .1;
        let event = Event::movement(&format!("{actor} {action}"), Some(last))?;
        if !returning {
            if let Some(other) = last.recipient.as_ref().filter(|r| *r != actor) {
                self.pending_actor = Some((actor.clone(), other.clone(), action.to_string()));
                return Some(format!("Do you mean {actor} or {other}?"));
            }
        }
        Some(self.record(event))
    }

    fn history(&self, item: &str) -> Option<Vec<usize>> {
        let item = ["the ", "her ", "his ", "their "]
            .iter()
            .find_map(|article| item.strip_prefix(article))
            .unwrap_or(item);
        let item = if item == "them" { "it" } else { item };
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
        Some(ids)
    }

    // Historical questions should not move the active pronoun back in time.
    pub(in crate::answer) fn previous_position(&mut self, q: &str) -> Option<(String, String)> {
        let question = q.strip_suffix(" before that")?;
        let (holder, item) = question
            .strip_prefix("who had ")
            .map(|s| (true, s))
            .or_else(|| question.strip_prefix("where was ").map(|s| (false, s)))?;
        let ids = self.history(item)?;
        let (&latest, earlier) = ids.split_last()?;
        let current = &self.records[latest];
        if earlier
            .iter()
            .any(|&i| self.records[i].object() != current.object())
        {
            return Some((
                format!("Which {} do you mean?", current.item),
                "Several objects match.".into(),
            ));
        }
        self.focus = Some(latest);
        let object = current.object();
        let current_step = current.summary();
        // An explicit handoff identifies the immediately preceding holder.
        if holder && matches!(current.base.as_str(), "give" | "lend") {
            return Some((
                format!("{} had the {object} before that.", current.actor),
                format!("{current_step}."),
            ));
        }
        let previous = earlier.last().map(|&i| &self.records[i]);
        let answer = previous.and_then(|e| match (holder, e.base.as_str()) {
            (false, "put") => Some(format!(
                "The {object} was {} before that.",
                e.place.as_ref()?
            )),
            (true, "give" | "lend") => Some(format!(
                "{} had the {object} before that.",
                e.recipient.as_ref()?
            )),
            (true, "hold" | "find" | "pick") => {
                Some(format!("{} had the {object} before that.", e.actor))
            }
            _ => None,
        });
        match (answer, previous) {
            (Some(reply), Some(event)) => {
                Some((reply, format!("{}. Then {current_step}.", event.summary())))
            }
            _ => Some((
                format!(
                    "I don't know the earlier {} of the {object}.",
                    if holder { "holder" } else { "location" }
                ),
                format!("I only know this step: {current_step}."),
            )),
        }
    }

    // Replay the bounded history on demand. Forgetting, corrections and
    // reloads therefore cannot leave stale links in a separate cache.
    pub(super) fn spatial_path(&self, index: usize) -> Option<Vec<(String, usize)>> {
        let mut world = lexicon_cosmos::World::default();
        let mut ids: Vec<_> = (0..self.records.len()).collect();
        self.chronological(&mut ids);
        for i in ids {
            let e = &self.records[i];
            let item = e.object();
            match e.base.as_str() {
                "put" => {
                    if let Some((relation, target)) =
                        e.place.as_deref().and_then(|s| s.split_once(" the "))
                    {
                        world.place(&item, relation, target, i);
                    } else {
                        world.detach(&item);
                    }
                }
                "give" | "lend" | "lose" | "hold" | "find" | "pick" => world.detach(&item),
                _ => {}
            }
        }
        let path = world.location(&self.records.get(index)?.object())?;
        Some(
            path.iter()
                .map(|step| {
                    (
                        format!("{} the {}", step.relation, step.target),
                        step.source,
                    )
                })
                .collect(),
        )
    }

    pub(super) fn location_evidence(&self, index: usize) -> String {
        if let Some(path) = self
            .spatial_path(index)
            .filter(|p| p.len() > 1 && p[0].1 == index)
        {
            return path
                .iter()
                .map(|(_, i)| self.records[*i].summary())
                .collect::<Vec<_>>()
                .join(". ");
        }
        self.records[index].summary()
    }

    pub(super) fn whereabouts(&mut self, q: &str) -> Option<String> {
        let q = q.strip_suffix(" now").unwrap_or(q);
        let (holder, item) = q.strip_prefix("who has ").map(|s| (true, s)).or_else(|| {
            q.strip_prefix("where is ")
                .or_else(|| q.strip_prefix("where are "))
                .map(|s| (false, s))
        })?;
        let ids = self.history(item)?;
        let i = *ids.last()?;
        let event = &self.records[i];
        if ids
            .iter()
            .any(|&j| self.records[j].object() != event.object())
        {
            return Some(format!("Which {} do you mean?", event.item));
        }
        let reply = match (holder, event.base.as_str()) {
            (true, "give" | "lend") => {
                format!("{} has the {}.", event.recipient.as_ref()?, event.object())
            }
            (true, "hold" | "find" | "pick") => {
                format!("{} has the {}.", event.actor, event.object())
            }
            (false, "put") => {
                let place = match self.spatial_path(i) {
                    Some(path) if path[0].1 == i => path
                        .into_iter()
                        .map(|(place, _)| place)
                        .collect::<Vec<_>>()
                        .join(", "),
                    None if event.place.as_deref()?.contains(" the ") => {
                        return Some(
                            "Those locations conflict. Which placement should I use?".into(),
                        );
                    }
                    _ => event.place.clone()?,
                };
                let be = if q.starts_with("where are ") {
                    "are"
                } else {
                    "is"
                };
                format!("The {} {be} {place}.", event.object())
            }
            _ => return None,
        };
        self.focus = Some(i);
        Some(reply)
    }
}
