//! Explicit witnesses, absences and testimony in simple relocation stories.
use super::super::realize::{Mode, clause};
use lexicon_logos::situation::World;

#[derive(Clone, Debug, Default)]
pub(in crate::answer) struct Perspective {
    world: World,
    names: std::collections::BTreeMap<String, String>,
    evidence: String,
    last_item: Option<String>,
}

fn bare(s: &str) -> &str {
    ["the ", "a ", "an "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s)
}

impl Perspective {
    fn name(&mut self, s: &str) -> Option<String> {
        if !s.starts_with(char::is_uppercase)
            || !s.chars().all(char::is_alphabetic)
            || matches!(s, "He" | "She" | "They" | "It")
        {
            return None;
        }
        let key = s.to_lowercase();
        self.names.insert(key.clone(), s.into());
        Some(key)
    }
    pub(super) fn parse(raw: &str) -> Option<Self> {
        let mut model = Self {
            evidence: raw.into(),
            ..Self::default()
        };
        for line in raw.split_terminator('.').map(str::trim) {
            let line = line.strip_prefix("Then ").unwrap_or(line);
            let (person, event) = line.split_once(' ')?;
            let actor = model.name(person)?;
            if matches!(event, "left" | "left the room" | "went outside") {
                model.world.leave(&actor);
            } else if matches!(
                event,
                "entered"
                    | "entered the room"
                    | "returned"
                    | "came back"
                    | "returned to the room"
                    | "watched"
            ) {
                model.world.enter(&actor);
            } else if let Some(goal) = event
                .strip_prefix("wanted to ")
                .or_else(|| event.strip_prefix("planned to "))
            {
                model.world.intend(&actor, goal);
            } else if let Some(rest) = event.strip_prefix("told ") {
                let (listener, fact) = rest.split_once(' ')?;
                let listener = model.name(listener)?;
                let fact = fact.strip_prefix("that ").unwrap_or(fact);
                let (object, place) = fact
                    .split_once(" was in ")
                    .or_else(|| fact.split_once(" is in "))?;
                model.world.report(&listener, bare(object), bare(place));
            } else {
                let rest = ["put ", "placed ", "hid ", "moved "]
                    .iter()
                    .find_map(|p| event.strip_prefix(p))?;
                let (object, place) = [" into ", " in ", " to "]
                    .iter()
                    .find_map(|p| rest.split_once(p))?;
                let object = if object == "it" {
                    model.last_item.clone()?
                } else {
                    bare(object).into()
                };
                if object.contains(" and ") || place.contains(" and ") {
                    return None;
                }
                model.world.place(&actor, &object, bare(place));
                model.last_item = Some(object);
            }
        }
        model.last_item.as_ref()?;
        Some(model)
    }
    pub(super) fn answer(&self, q: &str) -> Option<(String, String)> {
        let object = |s: &str| {
            if s == "it" {
                self.last_item.clone()
            } else {
                Some(bare(s).to_owned())
            }
        };
        let missing = "The passage doesn't say.".to_string();
        let reply = if let Some(item) = q.strip_prefix("where is ") {
            let item = object(item.trim_end_matches(" now"))?;
            clause(
                &format!("the {item}"),
                "be",
                &format!("in the {}", self.world.location(&item)?),
                Mode::Present,
            )
        } else if let Some(who) = q
            .strip_prefix("what did ")
            .and_then(|s| s.strip_suffix(" want to do"))
        {
            let name = self.names.get(who)?;
            self.world
                .intention(who)
                .map(|g| clause(name, "want", &format!("to {g}"), Mode::Past))
                .unwrap_or(missing)
        } else {
            let (who, item, kind) = if let Some((who, s)) = q
                .strip_prefix("where does ")
                .and_then(|s| s.split_once(" think "))
            {
                (who, object(s.strip_suffix(" is")?)?, "think")
            } else if let Some((who, s)) = q
                .strip_prefix("where will ")
                .and_then(|s| s.split_once(" look for "))
            {
                (who, object(s.trim_end_matches(" first"))?, "look")
            } else if let Some((who, s)) = q
                .strip_prefix("does ")
                .and_then(|s| s.split_once(" know where "))
            {
                (who, object(s.strip_suffix(" is")?)?, "know")
            } else {
                return None;
            };
            let name = self.names.get(who)?;
            match self.world.belief(who, &item) {
                None => missing,
                Some(place) => match kind {
                    "look" => clause(
                        name,
                        "look",
                        &format!("in the {place} first"),
                        Mode::Prediction,
                    ),
                    "know" if Some(place) != self.world.location(&item) => clause(
                        name,
                        "know",
                        &format!("the new location of the {item}"),
                        Mode::Negative,
                    ),
                    "know" => clause(
                        name,
                        "believe",
                        &format!("the {item} is in the {place}, which matches its location"),
                        Mode::Present,
                    ),
                    _ => clause(
                        name,
                        "think",
                        &format!("the {item} is in the {place}"),
                        Mode::Present,
                    ),
                },
            }
        };
        Some((
            reply,
            format!(
                "{} I tracked who was present for each move and what each person was told.",
                self.evidence
            ),
        ))
    }
}
