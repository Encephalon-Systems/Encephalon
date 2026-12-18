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

fn observation_time(end: &str) -> Option<(&str, &str)> {
    let by = end.strip_prefix("by ")?;
    timed(by).or_else(|| {
        let (season, rest) = by.split_once(' ')?;
        let season = season.trim_end_matches(',');
        matches!(season, "spring" | "summer" | "autumn" | "fall" | "winter")
            .then_some((season, rest))
    })
}

// "Glasses" can be eyewear. Check the explicit singular against the
// stated plural before falling back to the lexicon's irregular forms.
fn one_of<'a>(line: &'a str, plural: &str, v: &Validator) -> Option<(&'a str, &'a str)> {
    let (noun, action) = line.strip_prefix("one ")?.split_once(' ')?;
    (lexicon_grammaticae::lexicon::plural_form(noun) == plural
        || v.lexicon.singular_of(plural) == noun)
        .then_some((noun, action))
}

// Split only coordinated descriptions of the same pair. Keep the
// original sentences for evidence, including punctuation and case.
fn clauses(lines: &[String]) -> Option<[String; 4]> {
    let clean = |s: &str| s.trim_end_matches('.').to_lowercase();
    match lines {
        [start, one, other, end] => Some([clean(start), clean(one), clean(other), clean(end)]),
        [start, both, end] => {
            let both = clean(both);
            let (one, rest) = both.split_once(" and the other ")?;
            if !one.starts_with("one ") || rest.contains(" and ") {
                return None;
            }
            Some([
                clean(start),
                one.trim_end_matches(',').into(),
                format!("the other {rest}"),
                clean(end),
            ])
        }
        _ => None,
    }
}

fn pair_noun(text: &str) -> Option<&str> {
    text.strip_prefix("two ")
        .or_else(|| text.strip_prefix("a pair of "))
}

// A story's "last Tuesday" is relative to its narrator. Preserve it
// without assigning a date from the reader's clock.
fn setup_event(start: &str) -> Option<(&str, &str)> {
    if let Some(rest) = start
        .strip_prefix("on ")
        .or_else(|| start.strip_prefix("at "))
    {
        return timed(rest);
    }
    if let Some(rest) = start.strip_prefix("last ") {
        let (day, event) = rest.split_once(' ')?;
        let day = day.trim_end_matches(',');
        return lexicon_chronos::WEEK
            .contains(&day)
            .then_some((&start[.."last ".len() + day.len()], event));
    }
    if let Some((event, day)) = start.rsplit_once(" last ") {
        return lexicon_chronos::WEEK
            .contains(&day)
            .then_some((&start[event.len() + 1..], event));
    }
    let (event, day) = start.rsplit_once(" on ")?;
    lexicon_chronos::WEEK.contains(&day).then_some((day, event))
}

fn setup_time(time: &str) -> String {
    if let Some(day) = time.strip_prefix("last ") {
        return format!("Last {}.", cap(day));
    }
    if lexicon_chronos::WEEK.contains(&time) {
        format!("On {}.", cap(time))
    } else {
        format!("At {time}.")
    }
}

fn label(condition: &str) -> Option<&str> {
    match bare(condition) {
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
        let [start, one, other, end] = clauses(&lines)?;
        let (time, event) = setup_event(&start)?;
        let (actor, objects) = event
            .split_once(" placed ")
            .or_else(|| event.split_once(" put "))?;
        let objects = pair_noun(objects)?;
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
        let (noun, action) = one_of(&one, plural, v)?;
        let first = action.strip_prefix("was in ")?;
        let second = other
            .strip_prefix("the other was in ")
            .or_else(|| other.strip_prefix(&format!("the other {noun} was in ")))
            .or_else(|| {
                if lines.len() == 3 {
                    other.strip_prefix("the other in ")
                } else {
                    None
                }
            })?;
        let labels = [label(first)?, label(second)?];
        if labels[0] == labels[1] {
            return None;
        }
        let (deadline, result) = observation_time(&end)?;
        let (subject, quantity) = result
            .strip_prefix("the ")?
            .split_once(&format!(" {noun} had "))?;
        let observed = labels.iter().position(|&x| x == subject)?;
        let (comparison, unit) = quantity.split_once(' ')?;
        if unit != substance || !matches!(comparison, "more" | "less") {
            return None;
        }
        Some(Self {
            setup: lines[0].clone(),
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
        if q == format!("how many {plural} did {actor} use") {
            return Some((format!("Two {plural}."), self.setup.clone()));
        }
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
                return Some((setup_time(&self.time), self.setup.clone()));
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

fn bare(s: &str) -> &str {
    ["a ", "an ", "the "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s)
}

#[derive(Clone, Debug)]
pub(super) enum Observation {
    Containers(Pair),
    Plants(Plants),
}

impl Observation {
    pub fn parse(raw: &str, v: &Validator) -> Option<Self> {
        let first = raw.split_once('.')?.0.to_ascii_lowercase();
        if first.contains(" planted ") {
            Plants::parse(raw, v).map(Self::Plants)
        } else {
            Pair::parse(raw, v).map(Self::Containers)
        }
    }
    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        match self {
            Self::Containers(pair) => pair.answer(q),
            Self::Plants(plants) => plants.answer(q),
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Plants {
    setup: String,
    evidence: String,
    actor: String,
    crop: String,
    containers: Option<String>,
    subject: String,
    time: String,
    deadline: String,
    locations: [String; 2],
    observed: usize,
    comparison: String,
}

// Keep the preposition: a plant near a window need not be in it.
fn location(text: &str) -> Option<String> {
    let (prep, place) = text.split_once(' ')?;
    let place = bare(place);
    if !matches!(prep, "in" | "near" | "by" | "on" | "under" | "beside")
        || place.is_empty()
        || place.split_whitespace().count() > 3
        || !place.split_whitespace().all(|w| {
            w.chars().all(char::is_alphabetic) && !matches!(w, "and" | "or" | "not" | "if")
        })
    {
        return None;
    }
    Some(format!("{prep} the {place}"))
}

fn position(action: &str) -> Option<String> {
    let (verb, rest) = action.split_once(' ')?;
    if !matches!(
        verb,
        "stood" | "was" | "stayed" | "sat" | "remained" | "grew"
    ) {
        return None;
    }
    location(rest)
}

fn opposite(word: &str) -> Option<&'static str> {
    Some(match word {
        "taller" => "shorter",
        "shorter" => "taller",
        "larger" => "smaller",
        "smaller" => "larger",
        "greener" => "less green",
        "less green" => "greener",
        _ => return None,
    })
}

impl Plants {
    fn parse(raw: &str, v: &Validator) -> Option<Self> {
        let lines = super::sentences(raw);
        let [start, one, other, end] = clauses(&lines)?;
        let (time, event) = setup_event(&start)?;
        let (actor, objects) = event.split_once(" planted ")?;
        // Count only the noun governed by "two". Two pots of beans
        // do not establish the number of beans.
        let (crop, containers) = if let Some(plural) = pair_noun(objects) {
            (plural, None)
        } else {
            let (crop, pots) = objects.split_once(" in ")?;
            (bare(crop), Some(pair_noun(pots)?))
        };
        let plural = containers.unwrap_or(crop);
        if ![bare(actor), crop, plural]
            .iter()
            .all(|s| !s.is_empty() && s.chars().all(char::is_alphabetic))
            || matches!(bare(actor), "never" | "not" | "if" | "almost" | "maybe")
        {
            return None;
        }
        let (noun, first) = if let Some(place) = one.strip_prefix("one ").and_then(position) {
            (v.lexicon.singular_of(plural), place)
        } else {
            let (noun, rest) = one_of(&one, plural, v)?;
            (noun.to_string(), position(rest)?)
        };
        let subject = if containers.is_some() { "plant" } else { &noun };
        let second = other.strip_prefix("the other ")?;
        let second = second.strip_prefix(&format!("{noun} ")).unwrap_or(second);
        // In a coordinated clause the second location may share the verb.
        let second = position(second).or_else(|| {
            if lines.len() == 3 {
                location(second)
            } else {
                None
            }
        })?;
        if first == second {
            return None;
        }
        let locations = [first, second];
        let (deadline, result) = observation_time(&end)?;
        let (where_, comparison) = result
            .strip_prefix(&format!("the {subject} "))?
            .split_once(" was ")?;
        opposite(comparison)?;
        let key = location(where_)?;
        let observed = locations.iter().position(|p| p == &key)?;
        Some(Self {
            setup: lines[0].clone(),
            evidence: lines[1..].join(" "),
            actor: actor.into(),
            crop: crop.into(),
            containers: containers.map(String::from),
            subject: subject.into(),
            time: time.into(),
            deadline: deadline.into(),
            locations,
            observed,
            comparison: comparison.into(),
        })
    }
    fn answer(&self, q: &str) -> Option<(String, String)> {
        let (plural, verb) = match &self.containers {
            Some(pots) => (pots, "use"),
            None => (&self.crop, "plant"),
        };
        if q == format!("how many {plural} did {} {verb}", self.actor) {
            return Some((format!("Two {plural}."), self.setup.clone()));
        }
        if let Some(crop) = q.strip_prefix(&format!("when did {} plant ", self.actor)) {
            if bare(crop) != self.crop {
                return None;
            }
            let answer = setup_time(&self.time);
            return Some((answer, self.setup.clone()));
        }
        let desc = q.strip_prefix(&format!("which {} was ", self.subject))?;
        let desc = desc
            .strip_suffix(&format!(" by {}", self.deadline))
            .unwrap_or(desc);
        let index = if desc == self.comparison {
            self.observed
        } else if desc == opposite(&self.comparison)? {
            1 - self.observed
        } else {
            return None;
        };
        Some((
            format!("The {} {}.", self.subject, self.locations[index]),
            self.evidence.clone(),
        ))
    }
}

#[test]
fn plant_comparison_requires_distinct_matching_locations() {
    let mut lex = lexicon_grammaticae::Lexicon::new();
    lex.load_all();
    let v = Validator::new(&lex);
    let story = "On Sunday the gardeners planted peas in two boxes. One box sat on a shelf. The other box remained beside a door. By Tuesday the plant beside the door was shorter.";
    let plants = Observation::parse(story, &v).unwrap();
    assert_eq!(
        plants
            .answer("which plant was taller by tuesday")
            .unwrap()
            .0,
        "The plant on the shelf."
    );
    for q in [
        "how many peas did the gardeners plant",
        "which plant was taller by monday",
        "which plant was larger",
        "how many boxes did the students use",
        "when did the gardeners plant beans",
    ] {
        assert!(plants.answer(q).is_none(), "{q}");
    }
    for bad in [
        story.replace("on a shelf", "beside the door"),
        story.replace("beside the door", "near the door"),
        story.replace("was shorter", "was not shorter"),
        story.replace("two boxes", "three boxes"),
    ] {
        assert!(Observation::parse(&bad, &v).is_none(), "{bad}");
    }
}

#[test]
fn direct_pair_keeps_subject_and_date() {
    let mut lex = lexicon_grammaticae::Lexicon::new();
    lex.load_all();
    let v = Validator::new(&lex);
    let story = "The neighbors planted two roses on Friday. One rose grew by a gate. The other grew near a bench. By summer, the rose by the gate was larger.";
    let plants = Observation::parse(story, &v).unwrap();
    assert_eq!(
        plants.answer("which rose was smaller by summer").unwrap().0,
        "The rose near the bench."
    );
    assert_eq!(
        plants
            .answer("when did the neighbors plant the roses")
            .unwrap()
            .0,
        "On Friday."
    );
    for q in [
        "which tree was larger",
        "which rose was larger by winter",
        "how many pots did the neighbors use",
        "how many roses did the class plant",
    ] {
        assert!(plants.answer(q).is_none(), "{q}");
    }
    for bad in [
        story.replace("two roses", "three roses"),
        story.replace("rose by the gate", "rose near the gate"),
        story.replace("was larger", "was not larger"),
    ] {
        assert!(Observation::parse(&bad, &v).is_none(), "{bad}");
    }
}

#[test]
fn joined_pair_preserves_time_and_evidence() {
    let mut lex = lexicon_grammaticae::Lexicon::new();
    lex.load_all();
    let v = Validator::new(&lex);
    let setup = "Lena put a pair of jars of water outside last Friday.";
    let contrast = "One jar was in sunlight, and the other was in the shade.";
    let story = format!("{setup} {contrast} By sunset the sunny jar had less water.");
    let pair = Observation::parse(&story, &v).unwrap();
    let omitted = story.replace("other was in", "other in");
    assert!(Observation::parse(&omitted, &v).is_some());
    assert!(Observation::parse(&omitted.replace(", and the other", ". The other"), &v).is_none());
    assert_eq!(
        pair.answer("when did lena place the jars outside")
            .unwrap()
            .0,
        "Last Friday."
    );
    assert_eq!(
        pair.answer("how many jars did lena use").unwrap().0,
        "Two jars."
    );
    let (answer, evidence) = pair.answer("which jar had more water").unwrap();
    assert!(answer.contains("shaded") && evidence.contains(contrast));
    for bad in [
        story.replace("last Friday", "last someday"),
        story.replace("a pair of", "two pairs of"),
        story.replace("and the other", "or the other"),
        story.replace("the shade", "the shade and another was in sunlight"),
    ] {
        assert!(Observation::parse(&bad, &v).is_none(), "{bad}");
    }
    assert_eq!(
        setup_event("last tuesday, maya planted a pair of shrubs"),
        Some(("last tuesday", "maya planted a pair of shrubs"))
    );
}
