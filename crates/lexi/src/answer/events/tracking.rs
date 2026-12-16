use super::{Event, Events, cap};

// Preserve a possessive as an ordinary object modifier in the existing
// event format. A named owner can differ from the person moving the item.
fn determiner(word: &str, actor: &str) -> Option<String> {
    match word {
        "the" | "a" | "an" => Some("the".into()),
        "his" | "her" | "their" => Some(format!("{actor}'s")),
        _ => {
            let name = word
                .strip_suffix("'s")
                .or_else(|| word.strip_suffix("’s"))?;
            person(name).then(|| format!("{name}'s"))
        }
    }
}

fn target(place: &str) -> Option<(&str, &str)> {
    let (relation, phrase) = place.split_once(' ')?;
    let noun = phrase
        .strip_prefix("the ")
        .or_else(|| phrase.contains("'s ").then_some(phrase))?;
    Some((relation, noun))
}

fn person(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
        && word.chars().all(char::is_alphabetic)
        && !matches!(
            word,
            "I" | "You" | "He" | "She" | "They" | "It" | "We" | "Who" | "What"
        )
}

impl Event {
    pub(super) fn description(&self) -> String {
        let object = self.object();
        if object.contains("'s ") {
            cap(&object)
        } else if self.item.starts_with(char::is_uppercase) {
            object
        } else {
            format!("the {object}")
        }
    }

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
        let mut modifiers = Vec::new();
        let (verb, base, object, to, place) = match words.as_slice() {
            [_, verb @ ("handed" | "passed" | "gave"), to, article, item]
            | [
                _,
                verb @ ("handed" | "passed" | "gave"),
                article,
                item,
                "to",
                to,
            ] if person(to) => {
                let owner = determiner(article, actor)?;
                if owner != "the" {
                    modifiers.push(owner.to_lowercase());
                }
                (*verb, "give", *item, Some((*to).to_owned()), None)
            }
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
                article,
                item,
                prep @ ("in" | "on" | "inside" | "under" | "at" | "to"),
                destination,
                location,
            ] if location.chars().all(char::is_alphabetic)
                && match *verb {
                    "took" | "carried" => *prep == "to",
                    "moved" => true,
                    _ => *prep != "to",
                } =>
            {
                let owner = determiner(article, actor)?;
                if owner != "the" {
                    modifiers.push(owner.to_lowercase());
                }
                let destination = determiner(destination, actor)?;
                (
                    *verb,
                    "put",
                    *item,
                    None,
                    Some(format!(
                        "{} {destination} {location}",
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
            modifiers,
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
        let object = current.description();
        let current_step = current.summary();
        // An explicit handoff identifies the immediately preceding holder.
        if holder && matches!(current.base.as_str(), "give" | "lend") {
            return Some((
                format!("{} had {object} before that.", current.actor),
                format!("{current_step}."),
            ));
        }
        let previous = earlier.last().map(|&i| &self.records[i]);
        let answer = previous.and_then(|e| match (holder, e.base.as_str()) {
            (false, "put") => Some(format!(
                "{} was {} before that.",
                cap(&object),
                e.place.as_ref()?
            )),
            (true, "give" | "lend") => Some(format!(
                "{} had {object} before that.",
                e.recipient.as_ref()?
            )),
            (true, "hold" | "find" | "pick") => {
                Some(format!("{} had {object} before that.", e.actor))
            }
            _ => None,
        });
        match (answer, previous) {
            (Some(reply), Some(event)) => {
                Some((reply, format!("{}. Then {current_step}.", event.summary())))
            }
            _ => Some((
                format!(
                    "I don't know the earlier {} of {object}.",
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
                    if let Some((relation, target)) = e.place.as_deref().and_then(target) {
                        world.place(&item, relation, &target.to_lowercase(), i);
                    } else {
                        world.detach(&item);
                    }
                }
                "give" | "lend" | "lose" | "hold" | "find" | "pick" => world.detach(&item),
                _ => {}
            }
        }
        let path = world.location(&self.records.get(index)?.object())?;
        path.iter()
            .map(|step| Some((self.records.get(step.source)?.place.clone()?, step.source)))
            .collect()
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
        let normalized = q.replace('’', "'");
        let mut q = normalized.strip_suffix(" now").unwrap_or(&normalized);
        let follow_up;
        if let Some((prefix, noun)) = self.pending_owner.take() {
            // A reply may supply just the name, a possessive, or the
            // whole description. Only resolve names present in the history.
            let choice = q
                .strip_prefix("i meant ")
                .or_else(|| q.strip_prefix("i mean "))
                .unwrap_or(q);
            let owner = choice.strip_suffix(&format!(" {noun}")).unwrap_or(choice);
            let name = owner.strip_suffix("'s").unwrap_or(owner);
            if !name.is_empty() && name.chars().all(char::is_alphabetic) {
                let object = format!("{name}'s {noun}");
                if self.records.iter().any(|e| e.object() == object) {
                    follow_up = format!("{prefix}{object}");
                    q = &follow_up;
                } else if owner.ends_with("'s") {
                    let reply = format!(
                        "I don't have a record of {}. Whose {noun} did you mean?",
                        cap(&object)
                    );
                    self.pending_owner = Some((prefix, noun));
                    return Some(reply);
                }
            }
        }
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
            let mut owners = Vec::new();
            for &j in &ids {
                if let Some(owner) = self.records[j]
                    .modifiers
                    .first()
                    .filter(|s| s.ends_with("'s"))
                {
                    let label = cap(owner);
                    if !owners.contains(&label) {
                        owners.push(label);
                    }
                }
            }
            if owners.len() > 1 {
                self.focus = None;
                self.pending_owner = Some((q.strip_suffix(item)?.to_owned(), event.item.clone()));
                return Some(format!(
                    "Which {} do you mean, {}?",
                    event.item,
                    owners.join(" or ")
                ));
            }
            return Some(format!("Which {} do you mean?", event.item));
        }
        let reply = match (holder, event.base.as_str()) {
            (true, "give" | "lend") => {
                format!("{} has {}.", event.recipient.as_ref()?, event.description())
            }
            (true, "hold" | "find" | "pick") => {
                format!("{} has {}.", event.actor, event.description())
            }
            (false, "put") => {
                let place = match self.spatial_path(i) {
                    Some(path) if path[0].1 == i => path
                        .into_iter()
                        .map(|(place, _)| place)
                        .collect::<Vec<_>>()
                        .join(", "),
                    None if target(event.place.as_deref()?).is_some() => {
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
                format!("{} {be} {place}.", cap(&event.description()))
            }
            _ => return None,
        };
        self.focus = Some(i);
        Some(reply)
    }
}
