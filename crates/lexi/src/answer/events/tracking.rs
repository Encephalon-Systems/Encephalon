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

// Restrict descriptions to known modifiers so a second clause cannot
// be silently consumed as part of an object name.
fn described<'a>(words: &[&'a str], actor: &str) -> Option<(Vec<String>, &'a str)> {
    let (article, rest) = words.split_first()?;
    let (noun, adjectives) = rest.split_last()?;
    if adjectives.len() > 2 || !noun.chars().all(char::is_alphabetic) {
        return None;
    }
    let mut modifiers = Vec::new();
    let owner = determiner(article, actor)?;
    if owner != "the" {
        modifiers.push(owner.to_lowercase());
    }
    for word in adjectives {
        if !super::COLORS.contains(word)
            && !matches!(*word, "first" | "second" | "third" | "fourth")
        {
            return None;
        }
        modifiers.push((*word).into());
    }
    Some((modifiers, *noun))
}

fn place_phrase(words: &[&str], actor: &str, prep: &str) -> Option<String> {
    let (mut modifiers, noun) = described(words, actor)?;
    if let Some(owner) = modifiers.first_mut().filter(|m| m.ends_with("'s")) {
        *owner = cap(owner);
    } else {
        modifiers.insert(0, "the".into());
    }
    let relation = if prep == "to" { "at" } else { prep };
    Some(format!("{relation} {} {noun}", modifiers.join(" ")))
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
        if self.amount().is_some() {
            return object;
        }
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
        let (verb, base, modifiers, object, to, place) = match words.as_slice() {
            [
                _,
                verb @ ("handed" | "passed" | "gave"),
                phrase @ ..,
                "to",
                to,
            ]
            | [_, verb @ ("handed" | "passed" | "gave"), to, phrase @ ..]
                if person(to) =>
            {
                let (modifiers, item) = described(phrase, actor)?;
                (*verb, "give", modifiers, item, Some((*to).to_owned()), None)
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
                rest @ ..,
            ] => {
                let split = rest
                    .iter()
                    .position(|w| matches!(*w, "in" | "on" | "inside" | "under" | "at" | "to"))?;
                let prep = rest[split];
                match *verb {
                    "took" | "carried" if prep != "to" => return None,
                    "put" | "placed" | "left" if prep == "to" => return None,
                    _ => {}
                }
                let (modifiers, item) = match &rest[..split] {
                    ["it" | "them"] => {
                        let prior = last?;
                        (prior.modifiers.clone(), prior.item.as_str())
                    }
                    ["another", noun] if noun.chars().all(char::is_alphabetic) => {
                        (vec!["another".into()], *noun)
                    }
                    phrase => described(phrase, actor)?,
                };
                let place = place_phrase(&rest[split + 1..], actor, prep)?;
                (*verb, "put", modifiers, item, None, Some(place))
            }
            _ => return None,
        };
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
    // Ordinals live in ordinary event modifiers, so replay and profile
    // reload need no additional identity table or save format.
    pub(super) fn identify(&mut self, event: &mut Event) -> Result<(), String> {
        const ORDER: [&str; 4] = ["first", "second", "third", "fourth"];
        let tracked = |e: &Event| {
            matches!(
                e.base.as_str(),
                "give" | "lend" | "put" | "lose" | "hold" | "find" | "pick"
            )
        };
        if !tracked(event) || (!event.modifiers.is_empty() && event.modifiers != ["another"]) {
            return Ok(());
        }
        let item = &event.item;
        let mut plain = false;
        let mut used = 0;
        for prior in self
            .records
            .iter()
            .filter(|e| tracked(e) && e.item == *item)
        {
            if prior.modifiers.is_empty() {
                plain = true;
            } else if let [modifier] = prior.modifiers.as_slice() {
                if let Some(index) = ORDER.iter().position(|s| s == modifier) {
                    used = used.max(index + 1);
                }
            }
        }
        if event.modifiers.is_empty() {
            if used >= 2 && !plain {
                return Err(format!(
                    "Which {item} do you mean? Please include its number in the action."
                ));
            }
            return Ok(());
        }
        if plain && used == 0 {
            // References to this object as a container must follow its rename.
            for prior in &mut self.records {
                if tracked(prior) && prior.item == *item && prior.modifiers.is_empty() {
                    prior.modifiers.push("first".into());
                }
                if let Some((relation, target)) = prior.place.as_deref().and_then(target) {
                    if target == item {
                        prior.place = Some(format!("{relation} the first {item}"));
                    }
                }
            }
            used = 1;
        } else if plain || used == 0 || used >= ORDER.len() {
            return Err(format!("I need a distinct description for that {item}."));
        }
        event.modifiers = vec![ORDER[used].into()];
        Ok(())
    }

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
                let mut event = Event::movement(&format!("{actor} {action}"), Some(last))?;
                if let Err(prompt) = self.identify(&mut event) {
                    return Some(prompt);
                }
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
        let mut event = Event::movement(&format!("{actor} {action}"), Some(last))?;
        if !returning {
            if let Some(other) = last.recipient.as_ref().filter(|r| *r != actor) {
                self.pending_actor = Some((actor.clone(), other.clone(), action.to_string()));
                return Some(format!("Do you mean {actor} or {other}?"));
            }
        }
        if let Err(prompt) = self.identify(&mut event) {
            return Some(prompt);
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
                ) && (e.item == key
                    || e.object() == key
                    || (item != "it"
                        && key.rsplit_once(' ').is_some_and(|(modifier, noun)| {
                            e.item == noun && e.modifiers.iter().any(|m| m == modifier)
                        })))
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
                Some((reply, format!("{}. Then {current_step}.", event.said())))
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
    fn world(&self) -> lexicon_cosmos::World {
        let mut world = lexicon_cosmos::World::default();
        let mut ids: Vec<_> = (0..self.records.len()).collect();
        self.chronological(&mut ids);
        for i in ids {
            let e = &self.records[i];
            let item = e.object();
            use lexicon_semantica::SpatialChange::*;
            let change = match e.base.as_str() {
                "put" => e
                    .place
                    .as_deref()
                    .and_then(target)
                    .map_or(Unknown, |(relation, target)| Placed { relation, target }),
                "give" | "lend" => e.recipient.as_deref().map_or(Unknown, HeldBy),
                "hold" | "find" | "pick" => HeldBy(&e.actor),
                "lose" => Unknown,
                _ => continue,
            };
            world.apply(&item, change, i);
        }
        world
    }

    /// Whether the conversation has placed any object somewhere, so a
    /// "where" question is this tracker's to answer.
    pub(in crate::answer) fn tracks_objects(&self) -> bool {
        self.records.iter().any(|e| e.place.is_some())
    }

    /// Work on a fresh replay. Hypothetical placements have no saved event.
    pub(in crate::answer) fn spatial_question(&self, q: &str) -> Option<(String, String)> {
        let q = q.replace('’', "'");
        if let Some((item, container)) = q.strip_prefix("is the ")
            .and_then(|s| s.split_once(" still in the ")) {
            let world = self.world();
            if item == container || !world.entities().any(|k| k == item)
                || !self.records.iter().any(|e| e.place.as_deref().and_then(target)
                    .is_some_and(|(_, name)| name.eq_ignore_ascii_case(container))) {
                return None;
            }
            if let Some(path) = world.carried_with(item, container) {
                let proof = path.into_iter().map(|i| self.records[i].said())
                    .collect::<Vec<_>>().join(". ");
                return Some((format!("Yes, the {item} is still in the {container} according to the story."),
                    format!("{proof}. No later placement broke that chain.")));
            }
            return Some((format!("I can't confirm the {item} is still in the {container}."),
                "The latest placements don't establish that containment.".into()));
        }
        if let Some((item, container)) = q.strip_prefix("would ")
            .and_then(|s| s.split_once(" move if i moved ")) {
            let world = self.world();
            let key = item.strip_prefix("the ").unwrap_or(item);
            let parent = container.strip_prefix("the ").unwrap_or(container);
            if key == parent || !world.entities().any(|k| k == parent)
                || !world.entities().any(|k| k == key) {
                return None;
            }
            let Some(path) = world.carried_with(key, parent) else {
                return Some(("I can't tell whether it would move.".into(),
                    format!("I have no chain of placements inside {container}.")));
            };
            let proof = path.into_iter().map(|i| self.records[i].said())
                .collect::<Vec<_>>().join(". ");
            return Some((format!("Yes, {item} would move with {container}."),
                format!("{proof}. Moving a container carries its contents.")));
        }
        if let Some(container) = q
            .strip_prefix("how many objects are in ")
            .or_else(|| q.strip_prefix("how many things are in "))
            .or_else(|| q.strip_prefix("what is inside "))
            .or_else(|| q.strip_prefix("what's inside "))
        {
            let world = self.world();
            let key = container.strip_prefix("the ").unwrap_or(container);
            let items = world.contents(key)?;
            let evidence = if items.is_empty() {
                "I have no current placements inside it.".to_owned()
            } else {
                format!(
                    "Counting each recorded item once, including nested contents, I found {}.",
                    items.join(", ")
                )
            };
            let answer = if q.starts_with("how many") {
                format!(
                    "I'm tracking {} {} inside {container}.",
                    items.len(),
                    if items.len() == 1 {
                        "object"
                    } else {
                        "objects"
                    }
                )
            } else {
                evidence.clone()
            };
            return Some((answer, evidence));
        }
        let (query, movement) = q
            .strip_prefix("where would ")?
            .split_once(" be if i moved ")?;
        let (item, dest) = movement.split_once(" to ")?;
        let mut world = self.world();
        let resolve = |name: &str| {
            let key = name.strip_prefix("the ").unwrap_or(name);
            world
                .entities()
                .any(|candidate| candidate == key)
                .then(|| key.to_owned())
        };
        let key = resolve(query)?;
        let moved = resolve(item)?;
        let destination = dest.strip_prefix("the ").unwrap_or(dest);
        if destination.is_empty()
            || destination.len() > 64
            || !destination
                .split(' ')
                .all(|w| !w.is_empty() && w.chars().all(char::is_alphabetic))
        {
            return None;
        }
        if moved == destination
            || world
                .contents(&moved)
                .is_some_and(|items| items.contains(&destination))
        {
            return Some((
                "That would create a circular placement.".into(),
                "An object cannot contain itself.".into(),
            ));
        }
        let id = self.records.len();
        world.place(&moved, "at", destination, id);
        let path = world.location(&key)?;
        let mut places = Vec::new();
        let mut proof = Vec::new();
        for step in path {
            if step.source == id {
                places.push(format!("at {dest}"));
                proof.push(format!("I assumed you moved {item} to {dest}"));
            } else {
                let e = self.records.get(step.source)?;
                places.push(if step.relation == "with" {
                    format!("with {}", step.target)
                } else {
                    e.place.clone()?
                });
                proof.push(e.said());
            }
        }
        Some((
            format!("{} would be {}.", cap(query), places.join(", ")),
            format!("{}.", proof.join(". ")),
        ))
    }

    pub(super) fn spatial_path(&self, index: usize) -> Option<Vec<(String, usize)>> {
        let world = self.world();
        let path = world.location(&self.records.get(index)?.object())?;
        path.iter()
            .map(|step| {
                let place = if step.relation == "with" {
                    format!("with {}", step.target)
                } else {
                    self.records.get(step.source)?.place.clone()?
                };
                Some((place, step.source))
            })
            .collect()
    }

    pub(super) fn location_evidence(&self, index: usize) -> String {
        if let Some(path) = self
            .spatial_path(index)
            .filter(|p| p.len() > 1 && p[0].1 == index)
        {
            return path
                .iter()
                .enumerate()
                // The first follows "In the story, "; the rest open sentences.
                .map(|(n, (_, i))| if n == 0 { self.records[*i].summary() } else { self.records[*i].said() })
                .collect::<Vec<_>>()
                .join(". ");
        }
        self.records[index].summary()
    }

    fn ask_object(&mut self, prefix: String, options: Vec<String>) -> String {
        let labels = options
            .iter()
            .map(|s| if s.contains("'s ") { cap(s) } else { s.clone() })
            .collect::<Vec<_>>();
        self.focus = None;
        self.pending_object = Some((prefix, options));
        format!("Which do you mean, {}?", labels.join(" or "))
    }

    pub(super) fn whereabouts(&mut self, q: &str) -> Option<String> {
        let normalized = q.replace('’', "'");
        let mut q = normalized.strip_suffix(" now").unwrap_or(&normalized);
        let follow_up;
        if let Some((prefix, options)) = self.pending_object.take() {
            let choice = q
                .strip_prefix("i meant ")
                .or_else(|| q.strip_prefix("i mean "))
                .unwrap_or(q);
            let choice = choice.strip_prefix("the ").unwrap_or(choice);
            let choice = choice.strip_suffix(" one").unwrap_or(choice);
            let matches: Vec<_> = options
                .iter()
                .filter(|object| {
                    !choice.is_empty()
                        && choice.split_whitespace().all(|token| {
                            object
                                .split_whitespace()
                                .any(|part| part == token || part.strip_suffix("'s") == Some(token))
                        })
                })
                .cloned()
                .collect();
            match matches.as_slice() {
                [only] => {
                    follow_up = format!("{prefix}{only}");
                    q = &follow_up;
                }
                [] if choice.ends_with("'s") => {
                    self.pending_object = Some((prefix, options));
                    return Some("I don't have that owner listed. Whose did you mean?".into());
                }
                [] => {}
                _ => return Some(self.ask_object(prefix, matches)),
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
            let mut options = Vec::new();
            for &j in &ids {
                let object = self.records[j].object();
                if !options.contains(&object) {
                    options.push(object);
                }
            }
            return Some(self.ask_object(q.strip_suffix(item)?.to_owned(), options));
        }
        let reply = match (holder, event.base.as_str()) {
            (true, "put") => {
                let world = self.world();
                if let Some(person) = world.holder(&event.object()) {
                    format!("{} has {}.", cap(person), event.description())
                } else {
                    let path = self.spatial_path(i)?;
                    let places = path
                        .into_iter()
                        .map(|(place, _)| place)
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(
                        "I don't know who has {}. Its last recorded location was {places}.",
                        event.description()
                    )
                }
            }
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
