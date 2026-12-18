//! Interpret one item's origin and subsequent handoffs within a passage.
use lexicon_grammaticae::{
    lexicon::gender::{Gender, gender_of},
    rephrase::event_clauses,
};
use lexicon_semantica::{Referents, TIMES, named};

#[derive(Clone, Debug)]
struct Event {
    actor: String,
    verb: String,
    to: Option<String>,
    time: Option<String>,
    reason: Option<String>,
    source: usize,
}
#[derive(Clone, Debug, Default)]
pub(super) struct Story {
    pending: Option<String>,
    uncertain: Option<(String, usize)>,
    sources: Vec<String>,
    item: String,
    events: Vec<Event>,
    refs: Vec<(String, String, usize)>,
}
fn compatible(person: &str, pronoun: &str) -> bool {
    let target = if matches!(pronoun, "she" | "her") {
        Gender::Female
    } else {
        Gender::Male
    };
    gender_of(person.split_whitespace().last().unwrap_or(person)).is_none_or(|g| g == target)
}
fn dated(text: &str) -> (&str, Option<String>) {
    let lower = text.to_ascii_lowercase();
    for time in TIMES {
        if let Some(rest) = lower
            .strip_prefix(time)
            .and_then(|s| s.strip_prefix(", ").or_else(|| s.strip_prefix(' ')))
        {
            return (&text[text.len() - rest.len()..], Some(super::cap(time)));
        }
        if let Some(rest) = lower.strip_suffix(time).and_then(|s| s.strip_suffix(' ')) {
            return (&text[..rest.len()], Some(super::cap(time)));
        }
    }
    (text, None)
}
fn bare(s: &str) -> &str {
    ["the ", "an ", "a "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s)
}
fn dated_subject<'a>(line: &'a str, p: &str) -> Option<(&'a str, &'a str)> {
    let mut matches = line
        .match_indices(char::is_whitespace)
        .map(|(pos, c)| pos + c.len())
        .chain(std::iter::once(0))
        .filter_map(|start| {
            let (subject, action) = line[start..].split_once(' ')?;
            (subject.eq_ignore_ascii_case(p)
                && matches!(
                    action.split_whitespace().next()?,
                    "gave" | "passed" | "handed"
                ))
            .then_some((&line[..start], action))
        });
    let found = matches.next()?;
    matches.next().is_none().then_some(found)
}
impl Story {
    pub fn parse(raw: &str) -> Option<Self> {
        if raw.len() > 4096
            || ![" gave ", " handed ", " passed ", " was given to "]
                .iter()
                .any(|v| raw.contains(v))
        {
            return None;
        }
        let mut story = Self {
            sources: super::sentences(raw),
            ..Self::default()
        };
        let mut people = Referents::default();
        let mut weekday = None::<String>;
        for (source, line) in story.sources.iter().enumerate() {
            let clauses = event_clauses(line)?;
            let mut subject = None::<String>;
            for (i, clause) in clauses.iter().enumerate() {
                let text = clause.text.trim_start_matches("Then ");
                let relative = text.split_once(", ").and_then(|(prefix, rest)| {
                    let day = lexicon_chronos::weekday_later(
                        weekday.as_deref()?,
                        &prefix.to_ascii_lowercase(),
                    )?;
                    Some((rest, Some(format!("On {}", super::cap(day)))))
                });
                let (text, time) = relative.unwrap_or_else(|| dated(text));
                if !clause.relative {
                    weekday = time
                        .as_deref()
                        .and_then(|t| t.strip_prefix("On "))
                        .map(str::to_lowercase);
                }
                let (left, verb, right) = [
                    "bought",
                    "purchased",
                    "made",
                    "finished",
                    "painted",
                    "wrote",
                    "found",
                    "gave",
                    "handed",
                    "passed",
                ]
                .into_iter()
                .find_map(|v| {
                    if let Some(rest) = text.strip_prefix(&format!("{v} ")) {
                        return Some(("", v, rest));
                    }
                    text.split_once(&format!(" {v} ")).map(|(a, b)| (a, v, b))
                })?;
                let actor = if left.is_empty() {
                    subject.clone()?
                } else if matches!(left, "She" | "He" | "she" | "he") {
                    let p = left.to_lowercase();
                    let Some(name) = people.unique(|n| compatible(n, &p)) else {
                        if !story.events.is_empty() && matches!(verb, "gave" | "passed" | "handed")
                        {
                            story.uncertain = Some((p, source));
                            return Some(story);
                        }
                        return None;
                    };
                    let name = name.to_owned();
                    story.refs.push((p, name.clone(), source));
                    name
                } else if named(left) && !matches!(left, "The" | "Then" | "Yesterday") {
                    left.to_owned()
                } else if clause.relative {
                    let (poss, kin) = left.split_once(' ')?;
                    if !matches!(poss, "her" | "his")
                        || !matches!(
                            kin,
                            "brother" | "sister" | "father" | "mother" | "uncle" | "aunt"
                        )
                    {
                        return None;
                    }
                    let (main, _) = dated(&clauses.get(i + 1)?.text);
                    let owner = main.split_once(' ')?.0;
                    if !named(owner) || !compatible(owner, poss) {
                        return None;
                    }
                    format!("{owner}'s {kin}")
                } else {
                    return None;
                };
                let (object, to) = if matches!(verb, "gave" | "handed" | "passed") {
                    let (obj, target) = if let Some(pair) = right.split_once(" to ") {
                        pair
                    } else {
                        let (target, obj) = right.split_once(' ')?;
                        (obj, target)
                    };
                    if !named(target) || target == actor {
                        return None;
                    }
                    (obj, Some(target.to_string()))
                } else {
                    (right, None)
                };
                if object == "it" {
                    if story.item.is_empty() {
                        return None;
                    }
                    story
                        .refs
                        .push(("it".into(), format!("the {}", story.item), source));
                } else {
                    let item = bare(object);
                    if item == object || !item.chars().all(char::is_alphabetic) || item.is_empty() {
                        return None;
                    }
                    if !story.item.is_empty() && (story.item != item || !object.starts_with("the "))
                    {
                        return None;
                    }
                    story.item = item.into();
                }
                if to.is_none() && !story.events.is_empty() {
                    return None;
                }
                if !clause.relative {
                    subject = Some(actor.clone());
                }
                people.mention(&actor);
                if let Some(target) = &to {
                    people.mention(target);
                }
                if let Some(reason) = &clause.reason {
                    let pronoun = reason.split_whitespace().next()?;
                    if matches!(pronoun, "he" | "she") && compatible(&actor, pronoun) {
                        story.refs.push((
                            pronoun.into(),
                            format!("Most likely {actor}, the subject of the preceding clause"),
                            source,
                        ));
                    }
                }
                story.events.push(Event {
                    actor,
                    verb: verb.into(),
                    to,
                    time,
                    reason: clause.reason.clone(),
                    source,
                });
            }
        }
        (story.events.len() >= 2 && story.events.iter().any(|e| e.to.is_some())).then_some(story)
    }
    pub fn pending(&self) -> Option<&str> {
        self.pending.as_deref()
    }
    pub fn ask(&mut self, q: &str) -> Option<(String, String)> {
        let reply = self.answer(q)?;
        self.pending = self.uncertain.as_ref().map(|_| q.to_string());
        Some(reply)
    }

    // Only accept an explicitly mentioned candidate for the pending turn.
    pub fn clarify(&mut self, q: &str) -> Option<(String, String)> {
        let question = self.pending.take()?;
        let (p, id) = self.uncertain.as_ref()?;
        let choice = q
            .strip_prefix("i meant ")
            .or_else(|| q.strip_prefix("i mean "))
            .or_else(|| q.strip_prefix(&format!("{p} means ")))
            .unwrap_or(q);
        if choice.is_empty()
            || !choice.chars().all(char::is_alphabetic)
            || matches!(choice, "cancel" | "stop" | "why" | "hello" | "thanks")
        {
            return None;
        }
        let candidate = self
            .events
            .iter()
            .flat_map(|e| std::iter::once(&e.actor).chain(e.to.iter()))
            .find(|name| name.eq_ignore_ascii_case(choice) && compatible(name, p));
        let Some(name) = candidate else {
            self.pending = Some(question);
            return Some((
                "Please choose a matching person from the passage.".into(),
                self.sources[*id].clone(),
            ));
        };
        let mut lines = self.sources.clone();
        let (prefix, action) = dated_subject(&lines[*id], p)?;
        lines[*id] = format!("{prefix}{name} {action}");
        let Some(mut revised) = Self::parse(&lines.join(" ")) else {
            self.pending = Some(question);
            return Some((
                "That choice doesn't fit this handoff. Who sent the item?".into(),
                self.sources[*id].clone(),
            ));
        };
        revised.refs.push((p.clone(), name.clone(), *id));
        let reply = revised.ask(&question)?;
        *self = revised;
        Some(reply)
    }

    pub fn text(&self) -> String {
        self.sources.join(" ")
    }

    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        if let Some((p, id)) = &self.uncertain {
            return (q.starts_with("who ") || q.starts_with("when did ")).then(|| {
                (
                    format!("Who does “{p}” refer to in that handoff?"),
                    self.sources[*id].clone(),
                )
            });
        }
        let q = q.replace(['“', '”', '"'], "");
        let q = q.as_str();
        if let Some(p) = q
            .strip_prefix("who does ")
            .and_then(|s| s.strip_suffix(" refer to"))
        {
            let p = p.trim_matches('\'');
            let mut hits = self.refs.iter().filter(|r| r.0 == p);
            let (_, name, id) = hits.next()?;
            if hits.any(|r| r.1 != *name) {
                return None;
            }
            return Some((format!("{name}."), self.sources[*id].clone()));
        }
        let item = &self.item;
        let q = q.replace(&format!("the {item}"), "it");
        let q = q.as_str();
        let first = self.events.first()?;
        let purchase = matches!(first.verb.as_str(), "bought" | "purchased");
        let transfers = || self.events.iter().filter(|e| e.to.is_some());
        if let Some(name) = q.strip_prefix("when did ").and_then(|x| {
            x.strip_suffix(" receive it")
                .or_else(|| x.strip_suffix(" get it"))
        }) {
            let mut hits = transfers().filter(|e| {
                e.to.as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
            });
            let hit = hits.next()?;
            if hits.next().is_some() {
                return None;
            }
            let answer = hit.time.as_ref()?;
            return Some((format!("{answer}."), self.sources[..=hit.source].join(" ")));
        }
        if let Some(order) = q.strip_prefix("who received it ") {
            if let Some((direction, name)) = order
                .split_once(' ')
                .filter(|(d, _)| matches!(*d, "before" | "after"))
            {
                let steps: Vec<_> = transfers().collect();
                lexicon_logos::handoff_path(
                    steps
                        .iter()
                        .filter_map(|e| Some((e.actor.as_str(), e.to.as_deref()?, e.source))),
                )?;
                let mut hits = steps.iter().enumerate().filter(|(_, e)| {
                    e.to.as_deref()
                        .is_some_and(|n| n.eq_ignore_ascii_case(name))
                });
                let (index, _) = hits.next()?;
                if hits.next().is_some() {
                    return None;
                }
                let next = if direction == "before" {
                    index.checked_sub(1)?
                } else {
                    index + 1
                };
                return Some((
                    format!("{}.", steps.get(next)?.to.as_ref()?),
                    self.sources.join(" "),
                ));
            }
        }
        if matches!(
            q,
            "who has it now" | "who ended up with it" | "who received it last" | "who has it"
        ) {
            let Some((holder, proof)) = lexicon_logos::handoff_path(
                transfers().filter_map(|e| Some((e.actor.as_str(), e.to.as_deref()?, e.source))),
            ) else {
                return Some((
                    format!(
                        "{} received it last, but the passage leaves a gap between handoffs.",
                        transfers().last()?.to.as_ref()?
                    ),
                    self.sources.join(" "),
                ));
            };
            let evidence = proof
                .into_iter()
                .map(|id| self.sources[id].as_str())
                .collect::<Vec<_>>()
                .join(" ");
            return Some((format!("{holder}."), evidence));
        }
        if let Some(recipient) = q.strip_prefix("who gave it to ") {
            let mut hits = transfers().filter(|e| {
                e.to.as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(recipient))
            });
            let event = hits.next()?;
            if hits.next().is_some() {
                return None;
            }
            return Some((
                format!("{}.", event.actor),
                self.sources[event.source].clone(),
            ));
        }
        let (answer, e) = if first.to.is_none() && q == format!("who {} it", first.verb)
            || purchase && matches!(q, "who bought it" | "who purchased it")
        {
            (&first.actor, first)
        } else if first.to.is_none() && q == format!("when was it {}", first.verb) {
            (first.time.as_ref()?, first)
        } else if purchase && matches!(q, "why was it purchased" | "why was it bought") {
            return Some((
                format!("Because {}.", first.reason.as_ref()?),
                self.sources[first.source].clone(),
            ));
        } else {
            let mut steps = transfers();
            let event = steps.next()?;
            if steps.next().is_some() && q != "who received it first" {
                return None;
            }
            match q {
                "who received it"
                | "who received it first"
                | "who got it"
                | "who was it given to" => (event.to.as_ref()?, event),
                "who gave it away" | "who gave it" => (&event.actor, event),
                "when was it given away" | "when was it given" | "when was it handed over" => {
                    (event.time.as_ref()?, event)
                }
                "why was it given away" | "why was it given" => {
                    return Some((
                        format!("Because {}.", event.reason.as_ref()?),
                        self.sources[event.source].clone(),
                    ));
                }
                "what did they receive" => (item, event),
                _ => return None,
            }
        };
        Some((format!("{answer}."), self.sources[e.source].clone()))
    }
}

#[test]
fn time_and_reasons_stay_with_their_events() {
    let story =
        Story::parse("The painting that Julia finished last week was given to Leo by Anna.")
            .unwrap();
    assert_eq!(
        story.answer("when was it finished").unwrap().0,
        "Last week."
    );
    assert!(story.answer("when was it given away").is_none());
    let story =
        Story::parse("Nora bought a book. She gave it to Ben because he liked mysteries.").unwrap();
    assert!(story.answer("why was it bought").is_none());
    assert!(
        story
            .answer("why was it given")
            .unwrap()
            .0
            .contains("mysteries")
    );
    for bad in [
        "Nora bought a book. She never gave it to Alan.",
        "Nora bought a book. She gave a key to Alan.",
        "Nora bought a book. If she gave it to Alan.",
    ] {
        assert!(Story::parse(bad).is_none(), "{bad}");
    }
}
