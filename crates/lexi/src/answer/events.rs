//! Bounded, saveable event recall. Each question selects a whole record
//! before reading a field, so details from different transfers cannot mix.
mod tracking;
use super::Validator;
use lexicon_grammaticae::{WordType, roles::Role};

const ACTIONS: &[(&str, &str)] = &[
    ("gave", "give"),
    ("sent", "send"),
    ("lent", "lend"),
    ("showed", "show"),
    ("offered", "offer"),
    ("bought", "buy"),
    ("found", "find"),
    ("lost", "lose"),
    ("visited", "visit"),
    ("chased", "chase"),
    ("read", "read"),
    ("wrote", "write"),
    ("held", "hold"),
    ("saw", "see"),
    ("brought", "bring"),
    ("made", "make"),
    ("painted", "paint"),
    ("picked", "pick"),
    ("ate", "eat"),
];
const COLORS: &[&str] = &[
    "red", "orange", "yellow", "green", "blue", "purple", "pink", "black", "white", "gray", "grey",
    "brown", "gold", "silver", "violet",
];
use lexicon_semantica::TIMES;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Event {
    day: Option<i32>,
    actor: String,
    verb: String,
    base: String,
    recipient: Option<String>,
    item: String,
    modifiers: Vec<String>,
    time: Option<String>,
    place: Option<String>,
    reason: Option<String>,
}

use chrono::{Datelike, NaiveDate};

fn day(time: &str) -> Option<i32> {
    let today = lexicon_chronos::today();
    let ago = match time.to_lowercase().as_str() {
        "today" | "tonight" | "this morning" | "this afternoon" | "this evening" => 0,
        "yesterday" | "last night" => 1,
        t => {
            return Some(
                lexicon_chronos::weekday(today, t.strip_prefix("on ")?, false)?.num_days_from_ce(),
            );
        }
    };
    Some(today.num_days_from_ce() - ago)
}

pub(super) fn cap(s: &str) -> String {
    let mut chars = s.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

impl Event {
    fn from_transfer(t: lexicon_semantica::Transfer) -> Self {
        // Retain the existing postcard layout. A count is a numeric modifier.
        Self {
            modifiers: vec![t.quantity().to_string()],
            actor: t.actor,
            recipient: Some(t.recipient),
            item: t.surface,
            base: t.action.lemma().into(),
            verb: t.action.past().into(),
            reason: t.reason,
            day: t.time.as_deref().and_then(day),
            time: t.time,
            place: t.place,
        }
    }

    fn amount(&self) -> Option<i64> {
        let [n] = self.modifiers.as_slice() else {
            return None;
        };
        n.parse().ok()
    }

    fn parse(v: &Validator, raw: &str, lower: &str) -> Option<Self> {
        if lower.starts_with("analyze ")
            || lower.starts_with("analyse ")
            || lower.starts_with("because ")
            || lower.starts_with("remember ")
            || raw.contains(['?', '"', '“', '”', ';'])
            || super::is_interrogative(lower, raw)
            || lower.split_whitespace().any(|s| {
                matches!(
                    s,
                    "if" | "unless"
                        | "never"
                        | "not"
                        | "and"
                        | "or"
                        | "but"
                        | "maybe"
                        | "probably"
                        | "said"
                        | "that"
                        | "did"
                        | "would"
                        | "could"
                        | "might"
                        | "will"
                        | "should"
                        | "may"
                        | "can"
                )
            })
            || !lower
                .split_whitespace()
                .any(|s| ACTIONS.iter().any(|a| a.0 == s))
        {
            return None;
        }
        // Parse the main clause independently of a fronted time phrase.
        let mut raw = raw.trim();
        let front = TIMES.iter().find(|t| {
            raw.get(..t.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(t))
                && raw[t.len()..].starts_with([',', ' '])
        });
        if let Some(t) = front {
            raw = raw[t.len()..].trim_start_matches(',').trim_start();
        }
        let mut d = v.validate(raw);
        if d.is_negative
            || d.is_question
            || !d.grammar_issues.is_empty()
            || super::sense_objection(&d).is_some()
        {
            return None;
        }
        let w = &d.words;
        if w.len() < 3 || w.len() > 24 || w.len() != raw.split_whitespace().count() {
            return None;
        }
        // A name such as Bob can also be tagged as an imperative verb.
        if d.tags[0] == WordType::VerbBase
            && raw.starts_with(char::is_uppercase)
            && d.tags[1] == WordType::VerbPast
        {
            d.tags[0] = WordType::ProperNoun;
        }
        let parsed = d.clauses(v.lexicon);
        let [c] = parsed.as_slice() else { return None };
        let &(_, base) = ACTIONS.iter().find(|a| a.0 == w[c.predicate])?;
        if c.passive || c.subject.head + 1 != c.predicate || c.subject.head > 2 {
            return None;
        }
        let object = c.object.as_ref()?;
        let name = |i: usize| match w[i].as_str() {
            "i" | "me" => Some("you".to_owned()),
            "he" | "she" | "they" | "him" | "her" | "them" | "it" | "you" | "we" | "us" => None,
            _ if d.tags[i] == WordType::ProperNoun => Some(cap(&w[i])),
            _ => Some(w[i].clone()),
        };
        let actor = name(c.subject.head)?;
        let recipient = match &c.indirect_object {
            Some(a) => Some(name(a.head)?),
            None => None,
        };
        let item = name(object.head)?;
        let modifiers = object.modifiers.iter().map(|&i| w[i].clone()).collect();
        let time = TIMES
            .iter()
            .find(|t| lower.ends_with(&format!(" {t}")))
            .or(front)
            .map(|s| {
                s.strip_prefix("on ")
                    .map(|day| format!("on {}", cap(day)))
                    .unwrap_or_else(|| s.to_string())
            });
        let mut place = None;
        for (prep, arg) in &c.obliques {
            if arg.role != Role::Oblique
                || !matches!(
                    w[*prep].as_str(),
                    "in" | "at" | "near" | "through" | "outside" | "inside"
                )
            {
                continue;
            }
            let mut phrase = w[*prep..=arg.head].to_vec();
            *phrase.last_mut()? = name(arg.head)?;
            place = Some(phrase.join(" "));
        }
        Some(Self {
            actor,
            verb: w[c.predicate].clone(),
            base: base.into(),
            recipient,
            item,
            modifiers,
            day: time.as_deref().and_then(day),
            time,
            place,
            reason: None,
        })
    }
    // Resolve only an explicit object pronoun in a short transfer. Do not
    // guess the people or carry time/place over to the new event.
    fn continuation(&self, v: &Validator, raw: &str) -> Option<Self> {
        let mut words: Vec<_> = raw.split_whitespace().collect();
        if words
            .first()?
            .trim_end_matches(',')
            .eq_ignore_ascii_case("then")
        {
            words.remove(0);
        }
        if !matches!(
            words.get(1)?.to_lowercase().as_str(),
            "gave" | "lent" | "sent" | "offered" | "showed"
        ) {
            return None;
        }
        let i = words
            .iter()
            .position(|w| w.trim_end_matches('.').eq_ignore_ascii_case("it"))?;
        if !matches!(i, 2 | 3) {
            return None;
        }
        let object = format!("the {}", self.object());
        words[i] = &object;
        let expanded = words.join(" ");
        let event = Self::parse(v, &expanded, &super::normalize(&expanded))?;
        (event.item == self.item && event.recipient.is_some()).then_some(event)
    }

    fn time_label(&self) -> Option<String> {
        let time = self.time.as_ref()?;
        if self.day != day(time) {
            return Some(format!(
                "on {}",
                NaiveDate::from_num_days_from_ce_opt(self.day?)?
            ));
        }
        Some(time.clone())
    }

    fn object(&self) -> String {
        let mut phrase = self.modifiers.clone();
        phrase.push(self.item.clone());
        phrase.join(" ")
    }
    /// The summary opening a sentence.
    fn said(&self) -> String {
        cap(&self.summary())
    }
    fn summary(&self) -> String {
        // The actor is stored as its head word, so a common-noun actor lost
        // its determiner: "The dog ate the theorem." echoed "Got it. Dog
        // ate the theorem." Names are capitalised at parse time and "you" is
        // the user; anything else lowercase is a common noun and is said
        // definite — lowercase, since a summary is also said mid-sentence
        // ("In the story, the dog…"); `said` capitalises it to open one. (Stored as the head on purpose: the event save format is
        // positional, and the matchers compare head words.)
        let actor = if self.actor != "you" && self.actor.starts_with(char::is_lowercase) {
            format!("the {}", self.actor)
        } else {
            cap(&self.actor)
        };
        let mut words = vec![actor, self.verb.clone()];
        if let Some(r) = &self.recipient {
            words.push(r.clone());
        }
        words.push(self.description());
        if let Some(place) = &self.place {
            let destination = matches!(self.verb.as_str(), "took" | "carried" | "moved")
                && self.base == "put" && place.starts_with("at ");
            words.push(if destination { place.replacen("at ", "to ", 1) } else { place.clone() });
        }
        words.extend(self.time_label());
        words.join(" ")
    }
    // Subject and recipient are ordered. A bag of names cannot distinguish
    // "What did Alice give Bob?" from "What did Bob give Alice?".
    fn answers(&self, s: &str, keys: &[&str]) -> bool {
        if s.split_whitespace().any(|w| w == "my")
            && self.actor != "you"
            && self.recipient.as_deref() != Some("you")
        {
            return false;
        }
        if s.split_whitespace().any(|w| w == "me") && self.recipient.as_deref() != Some("you") {
            return false;
        }
        let words: Vec<_> = s.split_whitespace().collect();
        let participant = |name: &str, actual: &str| {
            actual.eq_ignore_ascii_case(name)
                || (matches!(name, "i" | "me") && actual == "you")
                || matches!(name, "she" | "he" | "him" | "her" | "they" | "them")
        };
        if let Some(pos) = words.iter().position(|w| *w == "did") {
            if let [person, action, rest @ ..] = &words[pos + 1..] {
                if matches!(*action, "receive" | "get") {
                    if !self
                        .recipient
                        .as_deref()
                        .is_some_and(|r| participant(person, r))
                    {
                        return false;
                    }
                } else if *action == self.base {
                    if !participant(person, &self.actor) {
                        return false;
                    }
                    if let Some(first) = rest.first() {
                        if self.recipient.is_some()
                            && !matches!(*first, "a" | "an" | "the" | "my" | "it" | "to" | "that")
                            && !self
                                .recipient
                                .as_deref()
                                .is_some_and(|r| participant(first, r))
                        {
                            return false;
                        }
                    }
                }
            }
        }
        if s.starts_with("who ") && words.get(1) == Some(&self.verb.as_str()) {
            if let (Some(r), Some(name)) = (&self.recipient, words.get(2)) {
                if !matches!(*name, "the" | "a" | "an" | "it" | "that") && !participant(name, r) {
                    return false;
                }
            }
        }
        let summary = self.summary().to_lowercase();
        keys.iter().all(|k| {
            self.base == *k
                || (matches!(*k, "today" | "yesterday") && self.day == day(k))
                || summary
                    .split_whitespace()
                    .any(|w| w == *k || (*k == "i" && w == "you"))
        })
    }

    fn color(&self) -> Option<String> {
        self.modifiers
            .iter()
            .find(|m| COLORS.contains(&m.as_str()))
            .cloned()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Bookmark {
    pub(super) index: usize,
    missing: Option<Field>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Field {
    Actor,
    Recipient,
    Item,
    Color,
    Time,
    Place,
    Summary,
    Reason,
    Confirm,
    Quantity,
}
use Field::*;

fn query(s: &str) -> Option<Field> {
    if s.starts_with("did ")
        && s.split_whitespace()
            .any(|w| ACTIONS.iter().any(|a| a.1 == w) || matches!(w, "receive" | "get"))
    {
        return Some(Confirm);
    }
    if s.starts_with("why did ") {
        return Some(Reason);
    }
    if s == "what about the colour" || s == "what about the color" {
        return Some(Color);
    }
    if s.starts_with("what colour") || s.starts_with("what color") {
        return Some(Color);
    }
    if s.starts_with("what happened") || s == "tell me about it" || s == "what did i tell you" {
        return Some(Summary);
    }
    if s.starts_with("when did ")
        || matches!(s, "when" | "and when" | "when was that" | "when was it")
    {
        return Some(Time);
    }
    if s.starts_with("where did ")
        || matches!(s, "where" | "and where" | "where was that" | "where was it")
    {
        return Some(Place);
    }
    if s.starts_with("who received")
        || s.starts_with("who got")
        || s.starts_with("who was it for")
        || s.starts_with("to whom ")
        || (s.starts_with("who did ") && s.ends_with(" to"))
    {
        return Some(Recipient);
    }
    if s.starts_with("who ")
        && (ACTIONS
            .iter()
            .any(|a| s.split_whitespace().nth(1) == Some(a.0))
            || s.ends_with(" from"))
    {
        return Some(Actor);
    }
    if s.starts_with("what did ") {
        return Some(Item);
    }
    None
}

#[derive(Debug, Clone, Default)]
pub(super) struct Events {
    pub(super) records: Vec<Event>,
    focus: Option<usize>,
    missing: Option<Field>,
    pending: Option<(Field, Vec<usize>)>,
    // An unresolved action is never included in the saved records.
    pending_actor: Option<(String, String, String)>,
    pending_object: Option<(String, Vec<String>)>,
}

impl Events {
    pub(super) fn is_followup(&self, q: &str) -> bool {
        query(q).is_some()
            || q == "and then"
            || (self.pending.is_some() && !q.starts_with("forget "))
    }

    pub(super) fn bookmark(&self) -> Option<Bookmark> {
        Some(Bookmark {
            index: self.focus?,
            missing: self.missing,
        })
    }

    // A saved event becomes a pronoun target only on an explicit resume.
    pub(super) fn resume(&mut self, bookmark: Bookmark) -> Option<String> {
        let summary = self.records.get(bookmark.index)?.said();
        self.end_focus();
        self.focus = Some(bookmark.index);
        let mut reply = format!("We were discussing this event. {summary}.");
        if let Some(field) = bookmark.missing {
            reply.push(' ');
            reply.push_str(&self.answer(bookmark.index, field));
        }
        Some(reply)
    }

    pub(super) fn refocus(&mut self, topic: &str) {
        self.end_focus();
        self.focus = self.records.iter().rposition(|e| e.object().eq_ignore_ascii_case(topic));
    }

    pub(super) fn end_focus(&mut self) {
        self.focus = None;
        self.pending_actor = None;
        self.pending_object = None;
        self.pending = None;
        self.missing = None;
    }

    pub(super) fn sync(&mut self, records: &[Event]) {
        if self.records != records {
            *self = Self {
                records: records.to_vec(),
                ..Self::default()
            };
        }
    }

    fn chronological(&self, ids: &mut [usize]) -> bool {
        if ids.iter().any(|&i| self.records[i].day.is_none()) {
            return false;
        }
        ids.sort_by_key(|&i| self.records[i].day);
        true
    }

    fn answer(&mut self, index: usize, field: Field) -> String {
        self.focus = Some(index);
        let e = &self.records[index];
        let value = match field {
            Actor => Some(e.actor.clone()),
            Recipient => e.recipient.clone(),
            Item if e.amount().is_some() => Some(e.object()),
            Item => Some(format!("the {}", e.object())),
            Quantity => Some(e.amount().map_or_else(|| "The amount was not specified".into(), |n| n.to_string())),
            Time => e.time_label(),
            Place => e.place.clone(),
            Color => e.color(),
            Summary => Some(e.said()),
            Confirm => Some(format!("Yes. {}", e.said())),
            Reason => e
                .reason
                .as_ref()
                .map(|r| format!("You said it was because {r}")),
        };
        if let Some(value) = value {
            return format!("{}.", cap(&value));
        }
        self.missing = Some(field);
        match field {
            Reason => "You haven't told me why. What was the reason?".into(),
            Place => "You haven't mentioned the place. Where did it happen?".into(),
            Time => "I don't know when that happened. When was it?".into(),
            Color => format!("What colour was the {}?", e.item),
            _ => "I don't know who received it.".into(),
        }
    }

    fn change(&mut self, raw: &str, s: &str, missing: Option<Field>) -> Option<String> {
        let index = self.focus?;
        let correction = [
            "actually, ",
            "actually ",
            "no, ",
            "i meant ",
            "correction: ",
        ]
        .iter()
        .find_map(|p| s.strip_prefix(p));
        let text = correction.unwrap_or(s);
        let value = text.strip_prefix("it was ").unwrap_or(text);
        if correction.is_none() && missing.is_none() && value == text {
            return None;
        }
        let e = &mut self.records[index];
        if let Some(reason) = value
            .strip_prefix("because ")
            .filter(|r| !r.is_empty() && (missing == Some(Reason) || correction.is_some()))
        {
            let reason = super::conversation::swap_person(reason);
            e.reason = Some(reason.clone());
            return Some(format!(
                "That explains why. {} because {reason}.",
                e.said()
            ));
        }
        if COLORS.contains(&value)
            && (correction.is_some() || missing == Some(Color) || e.color().is_none())
        {
            e.modifiers.retain(|m| !COLORS.contains(&m.as_str()));
            let pos = usize::from(e.modifiers.first().is_some_and(|m| m.ends_with("'s")));
            e.modifiers.insert(pos, value.into());
        } else if TIMES.contains(&value)
            && (correction.is_some() || missing == Some(Time) || e.time.is_none())
        {
            e.day = day(value);
            e.time = Some(value.into());
        } else if value.split_whitespace().count() >= 2
            && value.split_whitespace().count() <= 6
            && matches!(
                value.split_whitespace().next(),
                Some("at" | "in" | "near" | "outside" | "inside")
            )
            && (correction.is_some() || missing == Some(Place) || e.place.is_none())
        {
            let mut place: Vec<_> = raw
                .trim_end_matches(['.', '!'])
                .split_whitespace()
                .rev()
                .take(value.split_whitespace().count())
                .collect();
            place.reverse();
            e.place = Some(format!(
                "{} {}",
                place[0].to_lowercase(),
                place[1..].join(" ")
            ));
        } else {
            return None;
        }
        Some(format!("Thanks. {}.", e.said()))
    }

    pub(super) fn choices(&self) -> Option<String> {
        if let Some((_, objects)) = &self.pending_object {
            return Some(format!("Which do you mean, {}?", objects.join(" or ")));
        }
        let (_, ids) = self.pending.as_ref()?;
        Some(self.event_prompt(ids))
    }

    fn event_prompt(&self, ids: &[usize]) -> String {
        let options = ids
            .iter()
            .enumerate()
            .map(|(i, id)| format!("{} ({})", self.records[*id].said(), i + 1))
            .collect::<Vec<_>>();
        format!("Which event do you mean? {}", options.join(" or "))
    }

    fn select(&mut self, field: Field, ids: Vec<usize>) -> String {
        if ids.len() == 1 {
            return self.answer(ids[0], field);
        }
        let prompt = self.event_prompt(&ids);
        self.focus = None;
        self.pending = Some((field, ids));
        prompt
    }
    // A self-contained passage has its own temporary event history.
    pub(super) fn movements(raw: &str) -> Option<Self> {
        let mut story = Self::default();
        for sentence in raw.split(". ") {
            if let Some(mut event) = Event::movement(sentence, story.records.last()) {
                story.identify(&mut event).ok()?;
                story.record(event);
            } else {
                story.pronoun_action(sentence, &super::normalize(sentence))?;
                if story.pending_actor.is_some() {
                    return None;
                }
            }
        }
        (!story.records.is_empty()).then_some(story)
    }

    // Apply a group of actions together so a failed sentence cannot leave a
    // half-written sequence. The event list is bounded to 32 entries.
    pub(super) fn story_turn(&mut self, raw: &str) -> Option<(String, String)> {
        if raw.len() > 4096 {
            return None;
        }
        let mut sentences = raw.split(". ").peekable();
        let mut trial = self.clone();
        let mut result = None;
        while let Some(sentence) = sentences.next() {
            let q = super::normalize(sentence);
            let answer = trial.continue_story(sentence, &q)?;
            if trial.pending_actor.is_some() && sentences.peek().is_some() {
                return None;
            }
            result = Some(answer);
        }
        *self = trial;
        result
    }

    fn continue_story(&mut self, raw: &str, q: &str) -> Option<(String, String)> {
        if let Some(mut event) = Event::movement(raw, self.focus.and_then(|i| self.records.get(i))) {
            if let Err(prompt) = self.identify(&mut event) {
                return Some((prompt, "The item needs a unique description.".into()));
            }
            let evidence = format!("In the story, {}.", event.summary());
            self.record(event);
            return Some((evidence.clone(), evidence));
        }
        self.position(raw, q)
    }

    pub(super) fn position(&mut self, raw: &str, q: &str) -> Option<(String, String)> {
        if let Some(answer) = self.spatial_question(q).or_else(|| self.previous_position(q)) {
            return Some(answer);
        }
        let reply = self
            .pronoun_action(raw, q)
            .or_else(|| self.whereabouts(q))?;
        if self.pending_object.is_some() {
            return Some((reply, "Several objects match.".into()));
        }
        let evidence = format!("In the story, {}.", self.location_evidence(self.focus?));
        Some((reply, evidence))
    }

    fn record(&mut self, e: Event) -> String {
        let summary = e.summary();
        if let Some(i) = self
            .records
            .iter()
            .rposition(|other| other.summary() == summary)
            .filter(|&i| {
                i + 1 == self.records.len() || !matches!(e.base.as_str(), "put" | "give" | "lend")
            })
        {
            self.focus = Some(i);
            if e.reason.is_some() {
                self.records[i].reason = e.reason;
            }
            return format!("I remember. {}.", cap(&summary));
        }
        if self.records.len() == 32 {
            self.records.remove(0);
        }
        self.records.push(e);
        self.focus = Some(self.records.len() - 1);
        format!("Got it. {}.", cap(&summary))
    }

    pub(super) fn transferred(&mut self, v: &Validator, q: &str) -> Option<(String, String)> {
        let query = super::semantica::Amount::parse(q, v)?;
        let ids: Vec<_> = self
            .records
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let recipient = e.recipient.as_deref()?;
                (matches!(e.base.as_str(), "give" | "send" | "lend")
                    && query.context_matches(e.place.as_deref(), e.time_label().as_deref())
                    && query.matches(
                        &e.actor,
                        recipient,
                        &e.base,
                        &v.lexicon.singular_of(&e.item),
                    ))
                .then_some(i)
            })
            .collect();
        let first = self.records.get(*ids.first()?)?;
        let evidence = if ids.len() == 1 {
            format!("You told me that {}.", first.summary())
        } else {
            "Several transfers match those details.".into()
        };
        self.end_focus();
        Some((self.select(Quantity, ids), evidence))
    }

    pub fn respond(&mut self, v: &Validator, raw: &str, s: &str) -> Option<String> {
        if let Some(keys) = s.strip_prefix("recall the event about ").or_else(||s.strip_prefix("find events about ")) {
            let ids = lexicon_memoria::episode_matches(keys, self.records.iter().map(Event::summary));
            self.end_focus();
            return Some(if ids.is_empty() {
                "I don't have a matching event.".into()
            } else {
                self.select(Field::Summary, ids)
            });
        }
        if let Some(frame)=super::semantica::transfer(raw,v) {
            self.end_focus();
            return Some(self.record(Event::from_transfer(frame)));
        }
        let missing = self.missing.take();
        if let Some(reply) = self.pronoun_action(raw, s) {
            return Some(reply);
        }
        if let Some(reply) = self.whereabouts(s) {
            return Some(reply);
        }
        if let Some((field, ids)) = self.pending.take() {
            let key = s.trim_start_matches("the ").trim_end_matches(" one");
            let n = match key {
                "first" => Some(1),
                "second" => Some(2),
                "last" => Some(ids.len()),
                _ => key.parse().ok(),
            };
            if let Some(index) = n.and_then(|n| n.checked_sub(1)).and_then(|i| ids.get(i)) {
                return Some(self.answer(*index, field));
            }
            let hits: Vec<_> = ids
                .iter()
                .copied()
                .filter(|&i| {
                    self.records[i]
                        .summary()
                        .to_lowercase()
                        .split_whitespace()
                        .any(|w| w == key)
                })
                .collect();
            if !hits.is_empty() {
                return Some(self.select(field, hits));
            }
        }
        if !raw.ends_with('?') {
            if let Some(r) = self.change(raw, s, missing) {
                return Some(r);
            }
        }
        let cause = s
            .split_once(" because ")
            .filter(|(_, r)| !r.is_empty() && !raw.contains(['?', '"', '“', '”', ';']));
        let (action, statement) = match cause {
            Some((action, _)) => (
                action,
                raw.get(..raw.to_ascii_lowercase().find(" because ")?)?,
            ),
            None => (s, raw),
        };
        if let Some(mut e) =
            Event::movement(statement, self.focus.and_then(|i| self.records.get(i)))
                .or_else(|| {
                    self.focus
                        .and_then(|i| self.records[i].continuation(v, statement))
                })
                .or_else(|| Event::parse(v, statement, action))
        {
            if let Err(prompt) = self.identify(&mut e) { return Some(prompt); }
            e.reason = cause.map(|(_, r)| super::conversation::swap_person(r));
            return Some(self.record(e));
        }
        if self.records.is_empty() {
            return (s == "forget that event").then(|| "There isn't an event in focus.".into());
        }
        if matches!(
            s,
            "what happened next"
                | "what happened before that"
                | "what happened first"
                | "what happened last"
                | "and then"
        ) {
            let mut ids: Vec<_> = (0..self.records.len()).collect();
            let dated = self.chronological(&mut ids);
            let position = || ids.iter().position(|&i| Some(i) == self.focus);
            let i = match s {
                "what happened first" => Some(0),
                "what happened last" => Some(ids.len() - 1),
                "what happened before that" => position()?.checked_sub(1),
                _ => position()?.checked_add(1),
            };
            let basis = if !dated {
                "In the order you told me"
            } else if ids
                .windows(2)
                .any(|pair| self.records[pair[0]].day == self.records[pair[1]].day)
            {
                "By date, using story order for the same day"
            } else {
                "By date"
            };
            return Some(match i.and_then(|n| ids.get(n)) {
                Some(&i) => format!("{basis}, {}", self.answer(i, Summary)),
                None => "That's as far as the story goes so far.".into(),
            });
        }
        if s == "forget that event" {
            let Some(i) = self.focus.take() else {
                return Some("Which event do you mean?".into());
            };
            self.records.remove(i);
            return Some("I've forgotten that event.".into());
        }
        if let Some(i) = self.focus {
            let event = &self.records[i];
            if event.actor == "you"
                && event.verb == "lent"
                && matches!(
                    s,
                    "should i ask for it back" | "do you think i should ask for it back"
                )
            {
                if let Some(who) = &event.recipient {
                    return Some(format!(
                        "If you need the {}, you could ask {who} when you can have it back.",
                        event.object()
                    ));
                }
            }
            if let Some(color) = s
                .strip_prefix("was it ")
                .or_else(|| s.strip_prefix("is it "))
                .filter(|c| COLORS.contains(c))
            {
                return Some(match self.records[i].color() {
                    Some(actual) if color == actual => format!("Yes, it was {actual}."),
                    Some(actual) => format!("You described it as {actual}."),
                    None => self.answer(i, Color),
                });
            }
        }
        let Some(field) = query(s) else {
            self.focus = None;
            return None;
        };
        if matches!(
            s,
            "what did i tell you"
                | "tell me about it"
                | "what about the colour"
                | "what about the color"
        ) {
            return Some(self.answer(self.focus?, field));
        }
        let pronoun = s
            .split_whitespace()
            .any(|w| matches!(w, "it" | "him" | "her" | "them" | "he" | "she" | "they"));
        // Keep descriptive words as constraints. Order markers only select
        // transfers, so "last week" remains a time constraint elsewhere.
        const FRAME: &[&str] = &[
            "what", "why", "my", "where", "when", "who", "whom", "colour", "color", "did", "was",
            "is", "the", "a", "an", "it", "that", "and", "to", "he", "she", "they", "him", "her",
            "them", "for", "from", "got", "received", "receive", "get", "happen", "happened", "do",
            "tell", "about", "in", "at", "near", "me", "on",
        ];
        let keys: Vec<_> = s
            .split_whitespace()
            .filter(|w| {
                !FRAME.contains(w) && !(field == Recipient && matches!(*w, "first" | "last"))
            })
            .collect();
        if keys.is_empty() {
            return Some(self.answer(self.focus?, field));
        }
        let mut ids: Vec<_> = self
            .records
            .iter()
            .enumerate()
            .filter(|(_, e)| e.answers(s, &keys))
            .map(|(i, _)| i)
            .collect();
        if !ids.is_empty()
            && (s.starts_with("who got ") || s.starts_with("who received "))
            && (s.ends_with(" first") || s.ends_with(" last"))
        {
            self.chronological(&mut ids);
            let i = if s.ends_with(" first") {
                ids[0]
            } else {
                *ids.last()?
            };
            return Some(self.answer(i, field));
        }
        if pronoun {
            if let Some(i) = self.focus.filter(|i| ids.contains(i)) {
                let focused = &self.records[i];
                // A subject pronoun identifies an actor, not which of their objects.
                if matches!(s.split_whitespace().nth(2), Some("he" | "she" | "they"))
                    && s.starts_with("where did ") && !s.split_whitespace().any(|w| w == "it")
                {
                    ids.retain(|&j| self.records[j].actor == focused.actor);
                    if ids.iter().any(|&j| self.records[j].object() != focused.object()) {
                        return Some(self.select(field, ids));
                    }
                }
                return Some(self.answer(i, field));
            }
        }
        if ids.is_empty() {
            let relevant = s.starts_with("who received")
                || (field == Confirm
                    && keys
                        .iter()
                        .any(|k| self.records.iter().any(|e| e.base == *k)))
                || keys
                    .iter()
                    .any(|k| self.records.iter().any(|e| e.item.eq_ignore_ascii_case(k)));
            self.focus = None;
            return relevant.then(|| "I don't remember an event matching those details.".into());
        }
        Some(self.select(field, ids))
    }

    pub fn forget(&mut self, subject: &str) -> bool {
        self.end_focus();
        let count = self.records.len();
        self.records.retain(|e| {
            !super::mentions(&e.summary(), subject)
                && !e
                    .reason
                    .as_ref()
                    .is_some_and(|r| super::mentions(r, subject))
        });
        self.records.len() != count
    }

    pub fn explanation(&self) -> Option<String> {
        self.focus.map(|i| {
            format!(
                "You told me about this event earlier. {}",
                self.location_evidence(i) + "."
            )
        })
    }

    pub fn topic(&self) -> Option<String> {
        self.focus.map(|i| self.records[i].object())
    }
}
