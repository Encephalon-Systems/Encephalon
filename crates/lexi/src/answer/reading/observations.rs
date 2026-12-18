//! A timed setup, two contrasted conditions and a reported observation.
use super::{Validator, cap};

#[derive(Clone, Debug)]
pub(super) struct Pair {
    setup: String,
    time: String,
    actor: String,
    plural: String,
    noun: String,
    place: String,
    conditions: [String; 2],
    labels: [String; 2],
    observed: usize,
    deadline: String,
    comparison: String,
    substance: String,
    evidence: String,
}

fn timed(s: &str) -> Option<(&str, &str)> {
    let (time, rest) = s.split_once(' ')?;
    let time = time.trim_end_matches(',');
    (matches!(
        time,
        "dawn"
            | "sunrise"
            | "noon"
            | "midday"
            | "sunset"
            | "dusk"
            | "midnight"
            | "morning"
            | "afternoon"
            | "evening"
            | "night"
    ) || lexicon_chronos::WEEK.contains(&time))
    .then_some((time, rest))
}

fn label(condition: &str) -> Option<&str> {
    match condition.trim_start_matches("the ") {
        "shade" => Some("shaded"),
        "sun" | "sunlight" | "direct sunlight" => Some("sunny"),
        other => {
            let (adj, _) = other.split_once(' ')?;
            matches!(
                adj,
                "warm" | "cold" | "hot" | "cool" | "bright" | "dark" | "dry" | "damp"
            )
            .then_some(adj)
        }
    }
}

impl Pair {
    pub fn parse(raw: &str, v: &Validator) -> Option<Self> {
        let lines = super::sentences(raw);
        let [setup, _, _, _] = lines.as_slice() else {
            return None;
        };
        let lower = raw.trim_end_matches('.').to_lowercase();
        let parts: Vec<_> = lower.split(". ").collect();
        let [start, one, other, end] = parts.as_slice() else {
            return None;
        };
        let (time, event) = timed(
            start
                .strip_prefix("at ")
                .or_else(|| start.strip_prefix("on "))?,
        )?;
        let (actor, objects) = event
            .split_once(" placed two ")
            .or_else(|| event.split_once(" put two "))?;
        if actor
            .split_whitespace()
            .any(|s| matches!(s, "never" | "not" | "if" | "almost" | "maybe"))
        {
            return None;
        }
        let (objects, place) = objects.rsplit_once(' ')?;
        let place = match place {
            "outdoors" | "outside" => "outside",
            "indoors" | "inside" => "inside",
            _ => return None,
        };
        let (plural, substance) = objects
            .strip_prefix("identical ")
            .unwrap_or(objects)
            .split_once(" of ")?;
        if ![plural, substance]
            .iter()
            .all(|s| !s.is_empty() && s.chars().all(char::is_alphabetic))
        {
            return None;
        }
        let noun = v.lexicon.singular_of(plural);
        let first = one.strip_prefix(&format!("one {noun} was in "))?;
        let second = other
            .strip_prefix("the other was in ")
            .or_else(|| other.strip_prefix(&format!("the other {noun} was in ")))?;
        let labels = [label(first)?, label(second)?];
        if labels[0] == labels[1] {
            return None;
        }
        let (deadline, result) = timed(end.strip_prefix("by ")?)?;
        let (subject, quantity) = result
            .strip_prefix("the ")?
            .split_once(&format!(" {noun} had "))?;
        let observed = labels.iter().position(|&x| x == subject)?;
        let (comparison, unit) = quantity.split_once(' ')?;
        if unit != substance || !matches!(comparison, "more" | "less") {
            return None;
        }
        Some(Self {
            setup: setup.clone(),
            time: time.into(),
            actor: actor.into(),
            plural: plural.into(),
            noun: noun.to_string(),
            place: place.into(),
            conditions: [first.into(), second.into()],
            labels: labels.map(String::from),
            observed,
            deadline: deadline.into(),
            comparison: comparison.into(),
            substance: substance.into(),
            evidence: lines[1..].join(" "),
        })
    }

    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        let Self {
            actor,
            plural,
            noun,
            place,
            deadline,
            substance,
            ..
        } = self;
        if let Some(action) = q
            .strip_prefix(&format!("when did {actor} "))
            .or_else(|| q.strip_prefix(&format!("what time did {actor} ")))
        {
            let rest = action
                .strip_prefix("put the ")
                .or_else(|| action.strip_prefix("place the "))?;
            let (item, where_) = rest.split_once(' ')?;
            if item == plural
                && (where_ == place
                    || matches!(
                        (where_, place.as_str()),
                        ("outdoors", "outside") | ("indoors", "inside")
                    ))
            {
                return Some((
                    if lexicon_chronos::WEEK.contains(&self.time.as_str()) {
                        format!("On {}.", cap(&self.time))
                    } else {
                        format!("At {}.", self.time)
                    },
                    self.setup.clone(),
                ));
            }
        }
        let entity = |i: usize| format!("the {} {noun}", self.labels[i]);
        let answer = if let Some(rest) = q
            .strip_prefix(&format!("which {noun} had "))
            .or_else(|| q.strip_prefix(&format!("which {noun} contained ")))
        {
            let quantity = rest
                .strip_suffix(&format!(" by {deadline}"))
                .or_else(|| rest.strip_suffix(&format!(" at {deadline}")))
                .unwrap_or(rest);
            let (direction, unit) = quantity.split_once(' ')?;
            if unit != substance || !matches!(direction, "more" | "less") {
                return None;
            }
            let index = if direction == self.comparison {
                self.observed
            } else {
                1 - self.observed
            };
            format!("By {deadline}, {} had {direction} {unit}.", entity(index))
        } else if q
            == format!(
                "when did {} have {} {substance}",
                entity(self.observed),
                self.comparison
            )
        {
            format!("By {deadline}.")
        } else if let Some(index) = (0..2).find(|&i| q == format!("where was {}", entity(i))) {
            format!("In {}.", self.conditions[index])
        } else if self.labels[self.observed] == "sunny"
            && self.labels[1 - self.observed] == "shaded"
            && self.comparison == "less"
            && q == format!("what process most likely caused the {substance} loss")
        {
            let processes = super::super::knowledge::properties("loss_process", substance);
            let [process] = processes.as_slice() else {
                return None;
            };
            format!(
                "{} is possible because sunlight can warm the {substance}. The observation alone cannot prove the cause.",
                cap(process)
            )
        } else {
            return None;
        };
        Some((answer, self.evidence.clone()))
    }
}

#[test]
fn observations_need_matching_evidence() {
    let mut lex = lexicon_grammaticae::Lexicon::new();
    lex.load_all();
    let v = Validator::new(&lex);
    let story = "At noon the students placed two jars of water outside. One jar was in sunlight. The other was in the shade. By dusk the sunny jar had more water.";
    let pair = Pair::parse(story, &v).unwrap();
    for q in [
        "what process most likely caused the water loss",
        "which jar had more water by noon",
        "which jar had more milk",
        "when did the cooks put the jars outside",
    ] {
        assert!(pair.answer(q).is_none(), "{q}");
    }
    assert!(Pair::parse(&story.replace("the shade", "direct sunlight"), &v).is_none());
    assert!(Pair::parse(&story.replace("had more", "did not have more"), &v).is_none());
}
