//! English stays here. Only validated noun atoms enter fixed Prolog goals.
use super::Context;
use lexicon_enkyklios::{NounFacts, term_to_display};
use std::cell::RefCell;

thread_local! {
    static KB: RefCell<lexicon_enkyklios::Result<NounFacts>> =
        RefCell::new(NounFacts::load(
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../lexicon_enkyklios/knowledge")),
            &QUESTIONS.iter().map(|q| q.2).chain([
                "common_name", "usual_place", "useful_item", "possible_trace", "trace_action",
                "loss_process", "group_reference", "factor_level", "surface_type", "property_process", "material_behavior",
            ]).collect::<Vec<_>>(),
        ));
}

pub(super) fn properties(predicate: &str, noun: &str) -> Vec<String> {
    KB.with(|cell| {
        let mut db = cell.borrow_mut();
        let Some(items) = db
            .as_mut()
            .ok()
            .and_then(|db| db.values(predicate, &noun.replace(' ', "_")).ok())
        else {
            return Vec::new();
        };
        items
            .iter()
            .map(|item| term_to_display(item).replace('_', " "))
            .collect()
    })
}

fn cap(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| format!("{}{}", c.to_uppercase(), chars.as_str()))
        .unwrap_or_default()
}

type Pattern = (&'static str, &'static str, &'static str, &'static str);
const QUESTIONS: &[Pattern] = &[
    (
        "what factor varies in ",
        "",
        "environment_factor",
        "Environment",
    ),
    ("what does ", " need to grow", "growth_resource", "Growth"),
    ("what is ", " vulnerable to", "vulnerable_to", "Exposure"),
    ("what does ", " protect against", "protection_from", "Protection"),
    ("what kind of planet is ", "", "planet_class", "Planet class"),
    ("what type of planet is ", "", "planet_class", "Planet class"),
    ("what does ", " orbit", "orbits", "Orbits"),
    ("what do ", " orbit", "orbits", "Orbits"),
    ("which planet does ", " orbit", "orbits", "Orbits"),
    ("where does ", " orbit", "orbital_region", "Orbital region"),
    ("what are the moons of ", "", "has_moon", "Moons"),
    ("what moons does ", " have", "has_moon", "Moons"),
    ("which moons does ", " have", "has_moon", "Moons"),
    ("how many moons does ", " have", "moon_count", "Moon count"),
    ("what is the largest moon of ", "", "largest_moon", "Largest moon"),
    ("what is the biggest moon of ", "", "largest_moon", "Largest moon"),
    ("which is the largest moon of ", "", "largest_moon", "Largest moon"),
    ("which country is ", " in", "landmark_country", "Country"),
    ("what country is ", " in", "landmark_country", "Country"),
    ("what year did ", " happen", "event_year", "Year"),
    ("when did ", " happen", "event_year", "Year"),
    ("when was ", "", "event_year", "Year"),
    ("what is ", " used to do", "everyday_use", "Use"),
    ("what can i use ", " for", "everyday_use", "Use"),
    ("where would you usually find ", "", "item_location", "Typical location"),
    ("where might you find ", "", "item_location", "Typical location"),
    ("where would you most likely find ", "", "item_location", "Typical location"),
    ("what is the capital of ", "", "capital_city", "Capital"),
    ("which room might you find in ", "", "building_room", "Room"),
    ("what room might you find in ", "", "building_room", "Room"),
    ("what lives in ", "", "typical_inhabitant", "Inhabitant"),
    ("what does ", " cover", "covers_region", "Body region"),
    ("what is the purpose of ", "", "infrastructure_role", "Purpose"),
    ("which body system does ", " belong to", "part_of", "Body system"),
    ("what does ", " measure", "measures", "Measurement"),
    ("what do ", " measure", "measures", "Measurement"),
    ("what is ", " part of", "plant_whole", "Whole"),
    ("what is the role of ", "", "plant_role", "Role"),
    ("what kind of shelter does ", " use", "shelter", "Shelter"),
    ("where does ", " shelter", "shelter", "Shelter"),
    ("what is ", " made of", "made_of", "Typical material"),
    (
        "what property does ",
        " have",
        "material_property",
        "Typical property",
    ),
    ("what is an example of ", "", "property_example", "Example"),
    ("what can ", " cause", "weather_effect", "Possible effect"),
    ("where does ", " work", "workplace", "Typical workplace"),
    ("which continent is ", " in", "continent", "Continent"),
    ("what continent is ", " in", "continent", "Continent"),
    ("who is ", "", "kinship", "Relationship"),
    ("what does ", " study", "studies", "Subject"),
    ("how long is ", "", "duration", "Duration"),
    (
        "what family does ",
        " belong to",
        "instrument_family",
        "Instrument family",
    ),
    ("what is ", " used for", "everyday_use", "Use"),
    (
        "what does ",
        " usually contain",
        "usual_contents",
        "Contents",
    ),
    (
        "what is the function of ",
        "",
        "primary_function",
        "Primary function",
    ),
    ("what is the latin name of ", "", "latin_name", "Latin name"),
    ("what does ", " eat", "diet_item", "Foods"),
    ("what do ", " eat", "diet_item", "Foods"),
    ("where does ", " live", "habitat_type", "Habitats"),
    ("where do ", " live", "habitat_type", "Habitats"),
    (
        "what is the scientific name of ",
        "",
        "scientific_name",
        "Scientific name",
    ),
    (
        "what is ",
        " scientific name",
        "scientific_name",
        "Scientific name",
    ),
    (
        "how many players are on ",
        " team",
        "team_size",
        "Players per side",
    ),
    (
        "how many players play ",
        "",
        "team_size",
        "Players per side",
    ),
    (
        "how many players are there in ",
        "",
        "team_size",
        "Players per side",
    ),
    ("where is ", " played", "playing_area", "Playing area"),
    ("what equipment does ", " use", "equipment", "Equipment"),
    (
        "how many wheels does ",
        " have",
        "wheel_count",
        "Usual wheel count",
    ),
    (
        "how many wheels do ",
        " have",
        "wheel_count",
        "Usual wheel count",
    ),
    ("what powers ", "", "power_source", "Power source"),
    ("what color is ", "", "fruit_color", "Common colours"),
    ("what colour is ", "", "fruit_color", "Common colours"),
    ("where does ", " grow", "grows_on", "Grows on"),
    ("where do ", " grow", "grows_on", "Grows on"),
    (
        "what kind of fruit is ",
        "",
        "fruit_type",
        "Botanical fruit type",
    ),
    ("what is ", "", "noun_kind", "Category"),
    ("tell me about ", "", "noun_kind", "Category"),
];

pub(super) struct Fact {
    pub noun: String,
    pub predicate: &'static str,
    pub label: &'static str,
    pub values: Vec<String>,
}

pub(super) fn lookup(ctx: &Context, s: &str) -> Option<Fact> {
    let (name, predicate, label) = QUESTIONS.iter().find_map(|&(prefix, suffix, p, l)| {
        let noun = s.strip_prefix(prefix)?.strip_suffix(suffix)?;
        if noun.is_empty() || noun.starts_with("my ") {
            return None;
        }
        Some((noun, p, l))
    })?;
    named_fact(ctx, name, predicate, label).or_else(|| {
        // No moon listed may mean no moons at all: say so only where the
        // count is stated ("What are the moons of Venus?").
        (predicate == "has_moon")
            .then(|| named_fact(ctx, name, "moon_count", "Moon count"))
            .flatten()
            .filter(|fact| fact.values == ["0"])
    })
}

/// A named body's proper name ("Pluto", "the Moon"). Packs capitalise
/// common nouns' `common_name` too ('Bicycle'), so the capital proves
/// nothing; what does is that the thing is a body with an orbit.
fn proper_name(atom: &str) -> Option<String> {
    if properties("orbits", atom).is_empty() {
        return None;
    }
    properties("common_name", atom).into_iter().next()
}

/// What to call a value in a reply ("the Sun", "the Kuiper belt").
fn value_name(value: &str) -> String {
    properties("common_name", value).into_iter().next().unwrap_or_else(|| value.to_string())
}

fn list_of(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn named_fact(ctx: &Context, name: &str, predicate: &'static str, label: &'static str) -> Option<Fact> {
    // "What is a titan?" asks about the common noun, not the moon: a proper
    // name takes no indefinite article.
    let indefinite = name.starts_with("a ") || name.starts_with("an ");
    let name = match name {
        "it" | "its" | "they" => ctx.topic()?,
        n => ["the ", "a ", "an "]
            .iter()
            .find_map(|a| n.strip_prefix(a))
            .unwrap_or(n),
    };
    if name.is_empty()
        || name.len() > 64
        || !name.bytes().all(|b| b.is_ascii_lowercase() || b == b' ')
    {
        return None;
    }
    // A category from one pack must not silently choose a sense (e.g.
    // animal vs sports bat). Specific relations can still answer directly.
    if predicate == "noun_kind" && crate::concepts::senses::readings(name).nth(1).is_some() {
        return None;
    }
    let atom = name.replace(' ', "_");
    let ies = atom.strip_suffix("ies").map(|stem| format!("{stem}y"));
    let (noun, values) = KB.with(|cell| {
        let mut db = cell.borrow_mut();
        let db = db.as_mut().ok()?;
        for key in [
            Some(atom.as_str()),
            atom.strip_suffix('s'),
            atom.strip_suffix("es"),
            ies.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            let items = db.values(predicate, key).ok()?;
            let mut values = Vec::new();
            for row in &items {
                let value = term_to_display(row).replace('_', " ");
                if !values.contains(&value) {
                    values.push(value);
                }
            }
            if !values.is_empty() {
                return Some((key.replace('_', " "), values));
            }
        }
        None
    })?;
    if indefinite && predicate == "noun_kind" && proper_name(&noun).is_some() {
        return None;
    }
    Some(Fact { noun, predicate, label, values })
}

pub(super) fn respond(ctx: &mut Context, s: &str) -> Option<String> {
    if let Some(answer) = super::practical::respond(ctx, s) {
        return Some(answer);
    }
    render(ctx, lookup(ctx, s)?)
}

pub(super) fn revisit(ctx: &mut Context, name: &str, predicate: &'static str) -> Option<String> {
    let label = QUESTIONS.iter().find(|entry| entry.2 == predicate)?.3;
    render(ctx, named_fact(ctx, name, predicate, label)?)
}

fn render(ctx: &mut Context, fact: Fact) -> Option<String> {
    let Fact { noun, predicate, label, values } = fact;
    ctx.set_topic(&noun);
    ctx.topics.remember_relation(predicate);
    let article = if lexicon_grammaticae::utils::starts_with_vowel_sound(&noun)
        && !noun.starts_with("uni")
        && noun != "ukulele"
    {
        "an"
    } else {
        "a"
    };
    let subject = if article == "a" { "A" } else { "An" };
    let mut values = values;
    let last = values.pop()?;
    let last_value = last.clone();
    let list = if values.is_empty() {
        last
    } else {
        format!("{} and {last}", values.join(", "))
    };
    let value_article = if list.starts_with(['a','e','i','o','u']) { "an" } else { "a" };
    // A named body ("Pluto", "the Moon") is its own subject: no article.
    let body = proper_name(&noun).map(|name| cap(&name));
    ctx.explanation = Some(format!(
        "Lexicon Enkyklios lists {list} for {noun} under {} (Scryer Prolog {predicate}/2).",
        label.to_lowercase()
    ));
    Some(match predicate {
        "environment_factor" => format!("The relevant factor is {list}."),
        "growth_resource" => format!("{subject} {noun} needs {list} to grow."),
        "vulnerable_to" => format!("{} can be affected by {list}.", cap(&noun)),
        "protection_from" => format!("{subject} {noun} can help protect against {list}."),
        "item_location" => {
            let item = super::goals::item_phrase(&noun);
            format!("You might find {item} in {value_article} {list}.")
        }
        "material_property" => format!("{} can be {list}.", cap(&noun)),
        "studies" => format!("{} is the study of {list}.", cap(&noun)),
        "primary_function" => format!("One function of the {noun} is {list}."),
        "planet_class" => format!("{} is {value_article} {list}.", body.unwrap_or_else(|| cap(&noun))),
        "orbits" | "has_moon" | "largest_moon" | "orbital_region" => {
            let subject = body.unwrap_or_else(|| cap(&noun));
            let mut named: Vec<String> = values.iter().map(|v| value_name(v)).collect();
            named.push(value_name(&last_value));
            let named = list_of(&named);
            match predicate {
                "orbits" => format!("{subject} orbits {named}."),
                "orbital_region" => format!("{subject} orbits in {named}."),
                "largest_moon" => format!("The largest moon of {subject} is {named}."),
                _ => {
                    let count = values.len() + 1;
                    let complete = properties("moon_count", &noun).first().and_then(|c| c.parse::<usize>().ok()) == Some(count);
                    let verb = if !complete { "include" } else if count == 1 { "is" } else { "are" };
                    let moons = if count == 1 && complete { "The moon" } else { "The moons" };
                    format!("{moons} of {subject} {verb} {named}.")
                }
            }
        }
        "moon_count" => {
            let subject = body.unwrap_or_else(|| cap(&noun));
            match list.as_str() {
                "0" => format!("{subject} has no moons."),
                "1" => format!("{subject} has one moon."),
                _ => format!("{subject} has {list} moons."),
            }
        }
        "noun_kind" if body.is_some() => {
            let kind_article = if lexicon_grammaticae::utils::starts_with_vowel_sound(&list) { "an" } else { "a" };
            format!("{} is {kind_article} {list}.", body?)
        }
        "landmark_country" | "event_year" => {
            let name = properties("common_name", &noun).into_iter().next().unwrap_or(noun);
            if predicate == "event_year" {
                format!("The {name} took place in {list}.")
            } else {
                let country = list.split_whitespace().map(cap).collect::<Vec<_>>().join(" ");
                format!("{name} is in {country}.")
            }
        }
        "capital_city" => format!("The capital of {} is {}.", cap(&noun), list.split_whitespace().map(cap).collect::<Vec<_>>().join(" ")),
        "building_room" => format!("You might find {value_article} {list} in {article} {noun}."),
        "typical_inhabitant" => format!("{} {list} can live in {article} {noun}.", cap(value_article)),
        "covers_region" => format!("{subject} {noun} covers the {list}."),
        "infrastructure_role" => format!("{subject} {noun} is used for {list}."),
        "part_of" => format!("The {noun} is part of the {list}."),
        "measures" => format!("{subject} {noun} measures {list}."),
        "plant_whole" => format!("{subject} {noun} is part of {value_article} {list}."),
        "plant_role" => format!("One role of {article} {noun} is {list}."),
        "shelter" => format!("{subject} {noun} can shelter in {value_article} {list}."),
        "made_of" => format!("{subject} {noun} can be made of {list}."),
        "workplace" => format!("{subject} {noun} often works in a {list}."),
        "duration" => format!("{subject} {noun} lasts {list}."),
        "continent" => format!(
            "{} is in {}.",
            cap(&noun),
            list.split_whitespace()
                .map(cap)
                .collect::<Vec<_>>()
                .join(" ")
        ),
        "instrument_family" => format!("{subject} {noun} belongs to the {list} family."),
        "everyday_use" => format!("{subject} {noun} is commonly used for {list}."),
        "usual_contents" => format!("{subject} {noun} usually contains {list}."),
        "noun_kind" if list.ends_with("sport") => {
            let mut chars = noun.chars();
            format!(
                "{}{} is a {list}.",
                chars.next()?.to_ascii_uppercase(),
                chars.as_str()
            )
        }
        "grows_on" => format!("{subject} {noun} grows on a {list}."),
        "fruit_type" => {
            let a = if lexicon_grammaticae::utils::starts_with_vowel_sound(&list) {
                "an"
            } else {
                "a"
            };
            format!("Botanically, {article} {noun} is {a} {list}.")
        }
        "power_source" if list == "human power" => format!("{subject} {noun} is human-powered."),
        "power_source" => format!(
            "{subject} {noun} can run on {}.",
            list.replace(" and ", " or ")
        ),
        "habitat_type" => format!("{subject} {noun} can live in {}.", list.to_lowercase()),
        "noun_kind" => {
            let kind_article = if lexicon_grammaticae::utils::starts_with_vowel_sound(&list) {
                "an"
            } else {
                "a"
            };
            format!("{subject} {noun} is {kind_article} {list}.")
        }
        "wheel_count" => match list.as_str() {
            "0" => format!("{subject} {noun} normally has no wheels."),
            "1" => format!("{subject} {noun} normally has one wheel."),
            _ => format!("{subject} {noun} normally has {list} wheels."),
        },
        "team_size" => format!(
            "In {noun}, there are {} players per side.",
            list.replace(" and ", " or ")
        ),
        "playing_area" if lexicon_grammaticae::utils::starts_with_vowel_sound(&list) => {
            format!("You play {noun} on an {list}.")
        }
        "playing_area" => format!("You play {noun} on a {list}."),
        "diet_item" => format!("{subject} {noun} can eat {list}."),
        "scientific_name" => format!("The scientific name for {article} {noun} is {list}."),
        _ => format!("{label} for {noun}: {list}."),
    })
}
