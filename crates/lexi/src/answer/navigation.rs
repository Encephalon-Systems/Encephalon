//! Translate room and doorway descriptions into session-local Cosmos facts.
use lexicon_cosmos::navigation::Map;

fn room(raw: &str) -> Option<&str> {
    let name = raw.strip_prefix("the ").unwrap_or(raw);
    (!name.is_empty()
        && name.len() <= 48
        && name.split(' ').count() <= 3
        && name.split(' ').all(|word| {
            !word.is_empty()
                && word.chars().all(char::is_alphabetic)
                && !matches!(
                    word,
                    "and"
                        | "or"
                        | "if"
                        | "not"
                        | "but"
                        | "is"
                        | "was"
                        | "to"
                        | "from"
                        | "the"
                        | "unless"
                        | "except"
                )
        }))
    .then_some(name)
}
fn rooms<'a>(s: &'a str, sep: &str) -> Option<(&'a str, &'a str)> {
    let (a, b) = s.split_once(sep)?;
    Some((room(a)?, room(b)?))
}
fn person(s: &str) -> Option<&str> {
    (!s.is_empty()
        && s.len() <= 32
        && s.chars().all(char::is_alphabetic)
        && !matches!(s, "he" | "she" | "they" | "it" | "who"))
    .then_some(s)
}
fn label(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn record(map: &mut Map, s: &str) -> Option<String> {
    if let Some((a, b)) = rooms(s, " connects to ").or_else(|| rooms(s, " is connected to ")) {
        return map
            .update(a, b, true, None)
            .then(|| format!("I can travel between the {a} and the {b}."));
    }
    let (observer, door) = if let Some((name, rest)) = s.split_once(" saw ") {
        (
            Some(person(name)?),
            rest.strip_prefix("that ").unwrap_or(rest),
        )
    } else {
        (None, s)
    };
    let door = door.strip_prefix("the door between ")?;
    let (ends, state) = door
        .split_once(" is ")
        .or_else(|| door.split_once(" was "))?;
    let open = match state {
        "open" => true,
        "closed" | "shut" => false,
        _ => return None,
    };
    let (a, b) = rooms(ends, " and ")?;
    map.update(a, b, open, observer)
        .then(|| format!("The door between the {a} and the {b} is {}.", label(open)))
}

pub(super) fn respond(map: &mut Map, raw: &str) -> Option<(String, String)> {
    if raw.len() > 2048 {
        return None;
    }
    let q = super::normalize(raw);
    if !raw.contains('?')
        && (q.contains(" connects to ")
            || q.contains(" is connected to ")
            || q.contains("door between "))
        && !q.starts_with("is ")
        && !q.starts_with("does ")
    {
        let mut trial = map.clone();
        let mut result = None;
        for line in q.split(". ") {
            result = Some(record(&mut trial, line)?);
        }
        *map = trial;
        return Some((result?, raw.trim().to_owned()));
    }
    if map.is_empty() {
        return None;
    }
    if let Some(path) = [
        "how do i get from ",
        "how can i get from ",
        "what is the shortest route from ",
        "can i get from ",
    ]
    .iter()
    .find_map(|prefix| q.strip_prefix(prefix))
    {
        let (a, b) = rooms(path, " to ")?;
        let Some(route) = map.route(a, b) else {
            return Some((
                "I don't know an open route between those places.".into(),
                "The connections you've given me don't establish an open path.".into(),
            ));
        };
        let steps = route.len() - 1;
        let proof = if steps == 0 {
            "You're already there.".into()
        } else {
            route
                .windows(2)
                .map(|link| format!("The {} connects to the {}.", link[0], link[1]))
                .collect::<Vec<_>>()
                .join(" ")
        };
        return Some((
            format!(
                "Shortest known route ({} {}): {}.",
                steps,
                if steps == 1 { "step" } else { "steps" },
                route.join(" → ")
            ),
            proof,
        ));
    }
    let (who, ends, state) = if let Some(query) = q.strip_prefix("does ") {
        let (who, rest) = query.split_once(" think the door between ")?;
        let (ends, state) = rest.split_once(" is ")?;
        (Some(person(who)?), ends, state)
    } else {
        let (ends, state) = q.strip_prefix("is the door between ")?.rsplit_once(' ')?;
        (None, ends, state)
    };
    let (a, b) = rooms(ends, " and ")?;
    let asked = match state {
        "open" => true,
        "closed" | "shut" => false,
        _ => return None,
    };
    let Some(open) = map.state(a, b, who) else {
        return Some((
            "I don't know.".into(),
            "I have no matching observation of that door.".into(),
        ));
    };
    let proof = match who {
        Some(name) => format!(
            "{} last saw the door between the {a} and the {b} {}.",
            super::events::cap(name),
            label(open)
        ),
        None => format!(
            "The last reported state of the door between the {a} and the {b} was {}.",
            label(open)
        ),
    };
    Some((
        format!("{}. {proof}", if asked == open { "Yes" } else { "No" }),
        proof,
    ))
}
