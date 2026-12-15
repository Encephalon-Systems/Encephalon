//! A passage-local timeline. Moving a person moves exactly the objects
//! they currently carry. A handoff places both participants together.
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
struct Track {
    places: Vec<String>,
    evidence: Vec<usize>,
}

impl Track {
    fn visit(&mut self, place: &str, step: usize) {
        if self.places.last().is_none_or(|p| p != place) {
            self.places.push(place.into());
        }
        self.evidence.push(step);
    }
}

#[derive(Clone, Debug, Default)]
struct Item {
    carrier: Option<String>,
    track: Track,
}

#[derive(Clone, Debug, Default)]
pub(in crate::answer) struct Locations {
    people: BTreeMap<String, Track>,
    last_mover: Option<String>,
    items: BTreeMap<String, Item>,
    sentences: Vec<String>,
    focus: Option<String>,
    // Keep the question so a short clarification can answer it directly.
    pending: Option<(String, String, Vec<String>)>,
}

fn bare(s: &str) -> &str {
    ["the ", "a ", "an "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s)
}

fn phrase(s: &str) -> Option<&str> {
    let s = bare(s);
    ((1..=3).contains(&s.split_whitespace().count())
        && s.split_whitespace().all(|word| {
            word.chars().all(char::is_alphabetic)
                && !matches!(
                    word,
                    "and" | "or" | "but" | "because" | "not" | "if" | "to" | "in"
                )
        }))
    .then_some(s)
}

impl Locations {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        let mut scene = Self::default();
        for line in raw.split_terminator('.').map(str::trim) {
            // This reader follows mention order. The world reader handles
            // explicit story time, which must not become part of a place name.
            if [
                " yesterday",
                " this morning",
                " this afternoon",
                " this evening",
            ]
            .iter()
            .any(|suffix| line.ends_with(suffix))
            {
                return None;
            }
            scene.apply(line)?;
            scene.sentences.push(format!("{line}."));
        }
        (!scene.people.is_empty()).then_some(scene)
    }

    fn move_to(&mut self, name: &str, place: &str) {
        let step = self.sentences.len();
        self.people
            .entry(name.into())
            .or_default()
            .visit(place, step);
        for item in self
            .items
            .values_mut()
            .filter(|i| i.carrier.as_deref() == Some(name))
        {
            item.track.visit(place, step);
        }
    }

    fn candidates(&self, noun: &str) -> Vec<String> {
        if noun == "it" {
            return self.focus.iter().cloned().collect();
        }
        let noun = bare(noun);
        let suffix = format!(" {noun}");
        self.items
            .keys()
            .filter(|key| key.as_str() == noun || key.ends_with(&suffix))
            .cloned()
            .collect()
    }

    fn resolve(&self, noun: &str) -> Option<String> {
        let mut keys = self.candidates(noun);
        if keys.len() == 1 { keys.pop() } else { None }
    }

    fn apply(&mut self, line: &str) -> Option<()> {
        let continued = [
            "Then ",
            "After that ",
            "Following that ",
            "Afterwards ",
            "Next ",
        ]
        .iter()
        .find_map(|p| line.strip_prefix(p));
        let line = continued.unwrap_or(line);
        let (name, action) = line.split_once(' ')?;
        let actor = match name.to_lowercase().as_str() {
            "he" | "she" | "they" if self.people.len() == 1 => self.people.keys().next()?.clone(),
            "he" | "she" | "they" if continued.is_some() => self.last_mover.clone()?,
            "he" | "she" | "they" | "it" | "i" | "you" | "we" => return None,
            _ if name.starts_with(char::is_uppercase) && name.chars().all(char::is_alphabetic) => {
                name.to_owned()
            }
            _ => return None,
        };
        let step = self.sentences.len();
        let lower = action
            .strip_suffix(" there")
            .unwrap_or(action)
            .to_lowercase();
        self.last_mover = None;
        if let Some(place) = [
            "went to ",
            "walked to ",
            "moved to ",
            "ran to ",
            "was in ",
            "travelled to ",
            "traveled to ",
            "journeyed to ",
            "went back to ",
            "returned to ",
        ]
        .iter()
        .find_map(|s| lower.strip_prefix(s))
        {
            self.move_to(&actor, phrase(place)?);
            self.last_mover = Some(actor);
        } else if let Some(rest) = ["picked up ", "got ", "grabbed ", "took "]
            .iter()
            .find_map(|p| lower.strip_prefix(p))
        {
            let noun = if let Some((noun, place)) = rest.split_once(" in ") {
                self.move_to(&actor, phrase(place)?);
                noun
            } else {
                rest
            };
            let person = self.people.get(&actor)?;
            let place = person.places.last()?;
            let key = match self.candidates(noun).as_slice() {
                [] if noun != "it" => phrase(noun)?.to_owned(),
                [key] if noun == "it" || noun.starts_with("the ") => key.clone(),
                _ => return None,
            };
            let item = self.items.entry(key.clone()).or_default();
            if item.carrier.is_some() || item.track.places.last().is_some_and(|p| p != place) {
                return None;
            }
            item.carrier = Some(actor);
            item.track.evidence.extend(person.evidence.last());
            item.track.visit(place, step);
            self.focus = Some(key);
        } else {
            let (object, recipient) = if let Some(obj) =
                ["dropped ", "put down ", "discarded ", "left "]
                    .iter()
                    .find_map(|p| lower.strip_prefix(p))
            {
                (obj, None)
            } else {
                let (obj, to) = action.strip_prefix("gave ")?.split_once(" to ")?;
                if !to.starts_with(char::is_uppercase)
                    || !to.chars().all(char::is_alphabetic)
                    || to == actor
                {
                    return None;
                }
                (obj, Some(to))
            };
            let key = self.resolve(&object.to_lowercase())?;
            let item = self.items.get_mut(&key)?;
            if item.carrier.as_ref() != Some(&actor) {
                return None;
            }
            item.track.evidence.push(step);
            item.carrier = recipient.map(str::to_owned);
            if let Some(to) = recipient {
                let place = self.people.get(&actor)?.places.last()?.clone();
                self.move_to(to, &place);
            }
            self.focus = Some(key);
        }
        Some(())
    }

    fn proof(&self, track: &Track) -> String {
        let mut steps = track.evidence.clone();
        steps.sort_unstable();
        steps.dedup();
        steps
            .iter()
            .map(|&i| self.sentences[i].as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn person(&self, name: &str) -> Option<(&String, &Track)> {
        self.people
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
    }

    pub(super) fn answer(&mut self, q: &str) -> Option<(String, String)> {
        if let Some((question, target, options)) = self.pending.take() {
            let description = bare(q).trim_end_matches(" one");
            let mut matches = options.iter().filter(|key| {
                key.as_str() == description || key.starts_with(&format!("{description} "))
            });
            if let Some(key) = matches.next() {
                if matches.next().is_none() {
                    self.focus = Some(key.clone());
                    // Reuse the ordinary pronoun path for the selected object.
                    return self.answer(&question.replacen(&target, "it", 1));
                }
            }
        }
        let unknown = || {
            Some((
                "The passage doesn't say.".into(),
                "I couldn't establish that from the passage.".into(),
            ))
        };
        if let Some((subject, place)) = q.strip_prefix("is ").and_then(|s| s.split_once(" in ")) {
            let track = if let Some((_, t)) = self.person(subject) {
                t
            } else if let Some(key) = self.resolve(subject) {
                &self.items.get(&key)?.track
            } else {
                return unknown();
            };
            let reply = if track.places.last()? == bare(place) {
                "Yes."
            } else {
                "No."
            };
            return Some((reply.into(), self.proof(track)));
        }
        if let Some(name) = q
            .strip_prefix("what is ")
            .and_then(|s| s.strip_suffix(" carrying"))
        {
            let (name, _) = self.person(name)?;
            let carried: Vec<_> = self
                .items
                .iter()
                .filter(|(_, i)| i.carrier.as_ref() == Some(name))
                .collect();
            if carried.is_empty() {
                return unknown();
            }
            let list = carried
                .iter()
                .map(|(key, _)| format!("the {key}"))
                .collect::<Vec<_>>()
                .join(" and ");
            let proof = carried
                .iter()
                .map(|(_, i)| self.proof(&i.track))
                .collect::<Vec<_>>()
                .join(" ");
            let reply = format!("{name} is carrying {list}.");
            self.focus = (carried.len() == 1).then(|| carried[0].0.clone());
            return Some((reply, proof));
        }
        let (target, before, who, check) = if let Some(obj) = q.strip_prefix("where is ") {
            (obj, None, false, None)
        } else if let Some(rest) = q.strip_prefix("where was ") {
            let (obj, place) = rest.split_once(" before ")?;
            (obj, Some(bare(place)), false, None)
        } else if let Some(obj) = q.strip_prefix("who has ") {
            (obj, None, true, None)
        } else {
            let (name, obj) = q.strip_prefix("does ")?.split_once(" have ")?;
            (obj, None, true, Some(name))
        };
        let (subject, track) = if let Some((name, path)) = self.person(target) {
            if who {
                return None;
            }
            (name.clone(), path)
        } else {
            let options = self.candidates(target);
            if options.len() > 1 {
                self.focus = None;
                let choices = options.join(" or the ");
                self.pending = Some((q.into(), target.into(), options));
                return Some((
                    format!("Do you mean the {choices}?"),
                    format!("The passage mentions more than one {}.", bare(target)),
                ));
            }
            let Some(key) = options.into_iter().next() else {
                self.focus = None;
                return unknown();
            };
            self.focus = Some(key.clone());
            let item = &self.items[&key];
            if who {
                let holder = item.carrier.as_deref();
                let prefix = match check {
                    None => "",
                    Some(person) if holder.is_some_and(|n| n.eq_ignore_ascii_case(person)) => {
                        "Yes, "
                    }
                    Some(_) => "No, ",
                };
                let reply = match holder {
                    Some(name) => format!("{prefix}{name} has the {key}."),
                    None if check.is_some() => format!("No, nobody is carrying the {key}."),
                    None => format!("Nobody is carrying the {key}."),
                };
                return Some((reply, self.proof(&item.track)));
            }
            (format!("The {key}"), &item.track)
        };
        let reply = if let Some(place) = before {
            let Some(pair) = track.places.windows(2).rev().find(|w| w[1] == place) else {
                return unknown();
            };
            format!("{subject} was in the {}.", pair[0])
        } else {
            format!("{subject} is in the {}.", track.places.last()?)
        };
        Some((reply, self.proof(track)))
    }
}
