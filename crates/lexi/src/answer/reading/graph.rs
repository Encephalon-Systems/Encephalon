//! Join source-backed descriptions to spatial paths. Unsupported events
//! disable spatial replay so it cannot report an obsolete position.
use lexicon_grammaticae::rephrase::{movement_clause, transport_verb};
use lexicon_semantica::passage::{PassageGraph, Placement};

#[derive(Debug, Clone, Default)]
pub(super) struct Scene {
    graph: PassageGraph,
    absences: Vec<(String, usize)>,
    spatial: bool,
}

fn bare(s: &str) -> &str {
    ["the ", "a ", "an "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s)
}
fn noun(s: &str) -> bool {
    !s.is_empty()
        && s.split(' ').count() <= 3
        && s.split(' ').all(|w| {
            !w.is_empty()
                && w.chars().all(char::is_alphabetic)
                && !matches!(
                    w,
                    "not"
                        | "and"
                        | "or"
                        | "if"
                        | "it"
                        | "he"
                        | "she"
                        | "they"
                        | "in"
                        | "to"
                        | "on"
                        | "from"
                        | "at"
                )
        })
}

impl Scene {
    pub fn parse(raw: &str) -> Option<Self> {
        let mut scene = Self {
            spatial: true,
            ..Self::default()
        };
        let mut previous = None::<String>;
        let mut away = Vec::<String>::new();
        for (i, line) in super::sentences(raw).into_iter().enumerate() {
            if i >= 64 {
                return None;
            }
            let text = line.trim_end_matches('.').trim();
            let s = text.to_lowercase();
            scene.graph.sources.push(format!("{text}."));
            if let Some((subjects, resource)) = s
                .strip_prefix("both ")
                .and_then(|t| t.split_once(" received equal amounts of "))
            {
                if noun(subjects) && noun(resource) {
                    scene
                        .graph
                        .shared
                        .push((subjects.into(), resource.into(), i));
                }
            }
            let description = s.split_once(", only ").map_or(s.as_str(), |(_, tail)| tail);
            if let Some((subject, property)) = description
                .split_once(" was ")
                .or_else(|| description.split_once(" is "))
            {
                let subject = bare(subject);
                if property.chars().all(char::is_alphabetic) && !property.is_empty() {
                    if let Some((kind, location)) = subject.split_once(" by ") {
                        if noun(kind) && noun(bare(location)) {
                            scene
                                .graph
                                .properties
                                .push((property.into(), kind.into(), i));
                            scene.graph.placements.push(Placement {
                                actor: String::new(),
                                item: kind.into(),
                                relation: "by",
                                target: location.into(),
                                source: i,
                            });
                        }
                    } else if noun(subject) {
                        scene
                            .graph
                            .properties
                            .push((property.into(), subject.into(), i));
                        continue;
                    }
                }
            }
            if let Some((person, action)) = text
                .split_once(' ')
                .filter(|(name, _)| lexicon_semantica::named(name))
            {
                match action {
                    "left" | "left the room" | "went outside" | "went home" | "went away" => {
                        away.push(person.to_lowercase());
                        previous = None;
                        continue;
                    }
                    "returned" | "came back" | "entered the room" => {
                        away.retain(|n| !person.eq_ignore_ascii_case(n));
                        previous = None;
                        continue;
                    }
                    _ => {}
                }
            }
            let Some((actor, item, relation, target)) = movement_clause(text, previous.as_deref())
            else {
                previous = None;
                scene.spatial = false;
                continue;
            };
            // A recent subject alone is weak evidence if two participants fit.
            if matches!(text.split_whitespace().next(), Some("He" | "She" | "Then"))
                && text
                    .split_whitespace()
                    .take(2)
                    .any(|w| matches!(w, "He" | "She"))
                && scene.graph.placements.iter().any(|e| {
                    e.actor != actor
                        && lexicon_grammaticae::lexicon::gender::gender_of(&e.actor)
                            == lexicon_grammaticae::lexicon::gender::gender_of(actor)
                })
            {
                scene.spatial = false;
                continue;
            }
            let item = bare(item).to_lowercase();
            let target = bare(target).to_lowercase();
            if !lexicon_semantica::named(actor) || !noun(&item) || !noun(&target) {
                scene.spatial = false;
                continue;
            }
            for person in &away {
                if !actor.eq_ignore_ascii_case(person) {
                    scene.absences.push((person.clone(), i));
                }
            }
            let actor = actor.to_string();
            previous = if text.starts_with("While ") {
                None
            } else {
                Some(actor.clone())
            };
            scene.graph.placements.push(Placement {
                actor,
                item,
                relation,
                target,
                source: i,
            });
        }
        (!scene.graph.shared.is_empty()
            || !scene.graph.placements.is_empty()
                && (scene.spatial || !scene.graph.properties.is_empty()))
        .then_some(scene)
    }

    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        let g = &self.graph;
        if q.ends_with(" most likely testing") && q.starts_with("what was ") && !g.shared.is_empty()
        {
            use super::super::knowledge::properties;
            let mut found = Vec::new();
            for (i, source) in g.sources.iter().enumerate() {
                let text = source.trim_end_matches('.').to_lowercase();
                for marker in [" by a ", " in a ", " in an ", " by the ", " in the "] {
                    if let Some((_, location)) = text.rsplit_once(marker) {
                        if let Some(factor) = properties("environment_factor", location).first() {
                            let level = properties("factor_level", location).into_iter().next()?;
                            found.push((factor.clone(), level, i));
                        }
                    }
                }
            }
            if let [(a, x, i), (b, y, j)] = found.as_slice() {
                if a == b && x != y && !g.shared.iter().any(|(_, value, _)| value == a) {
                    let evidence = g.evidence(vec![*i, *j, g.shared[0].2]);
                    return Some((
                        format!("They were probably testing the effect of {a}."),
                        format!(
                            "{evidence} The two settings suggest different levels of {a}. That is an inference."
                        ),
                    ));
                }
            }
        }
        if let Some(group) = q
            .strip_prefix("what did both ")
            .and_then(|s| s.strip_suffix(" receive in equal amounts"))
        {
            let mut hits = g.shared.iter().filter(|(name, _, _)| name == group);
            let (_, resource, id) = hits.next()?;
            if hits.next().is_some() {
                return None;
            }
            return Some((format!("{}.", super::cap(resource)), g.evidence(vec![*id])));
        }
        if let Some(desc) = q
            .strip_prefix("where did the ")
            .and_then(|s| s.strip_suffix(" grow"))
        {
            let (attr, kind) = desc.split_once(' ')?;
            let (entity, id) = lexicon_logos::unique_property(&g.properties, attr, kind)?;
            let location = g
                .placements
                .iter()
                .find(|e| e.source == id && e.item == entity && e.relation == "by")?;
            return Some((format!("By {}.", location.target), g.evidence(vec![id])));
        }
        if !self.spatial {
            return None;
        }
        if let Some((verb, route)) = q
            .strip_prefix("who ")
            .and_then(|s| s.split_once(" the "))
            .filter(|(v, _)| *v == "moved" || transport_verb(v))
        {
            let (item, dest) = route.split_once(" to the ")?;
            let mut hits = g.placements.iter().filter(|e| {
                let source = g.sources[e.source].rsplit(", ").next().unwrap_or_default();
                let main = source.strip_prefix("Then ").unwrap_or(source);
                e.item == item
                    && e.target == dest
                    && (verb == "moved"
                        || (e.relation == "at"
                            && main.split_whitespace().nth(1).is_some_and(transport_verb)))
            });
            let event = hits.next()?;
            if hits.next().is_some() {
                return None;
            }
            return Some((format!("{}.", event.actor), g.evidence(vec![event.source])));
        }
        let mut hidden = Vec::new();
        let mut proof = Vec::new();
        let mut belief = false;
        let item = if let Some(question) = q.strip_prefix("where would ") {
            let (person, rest) = question.split_once(" look first for the ")?;
            if !g
                .placements
                .iter()
                .any(|p| p.actor.eq_ignore_ascii_case(person))
            {
                return None;
            }
            belief = true;
            hidden.extend(
                self.absences
                    .iter()
                    .filter(|(p, _)| p == person)
                    .map(|(_, id)| *id),
            );
            if let Some((item, condition)) = rest.split_once(" if ") {
                let (observer, actor) = condition
                    .strip_suffix(" moving it")?
                    .split_once(" missed ")?;
                use lexicon_grammaticae::lexicon::gender::{Gender, gender_of};
                if observer != person
                    && !matches!(
                        (observer, gender_of(person)),
                        ("he", Some(Gender::Male)) | ("she", Some(Gender::Female)) | ("they", _)
                    )
                {
                    return None;
                }
                let mut moves = g
                    .placements
                    .iter()
                    .filter(|e| e.actor.eq_ignore_ascii_case(actor) && e.item == item);
                let event = moves.next()?;
                if moves.next().is_some() || actor == person {
                    return None;
                }
                hidden.push(event.source);
                item
            } else {
                rest
            }
        } else if let Some(rest) = q.strip_prefix("where did the ") {
            rest.strip_suffix(" end up")?
        } else {
            let rest = q.strip_prefix("where is the ")?;
            rest.strip_suffix(" now").unwrap_or(rest)
        };
        let world = lexicon_cosmos::replay(g, &hidden);
        let key = if let Some((attr, kind)) = item.split_once(' ') {
            if let Some((entity, id)) = lexicon_logos::unique_property(&g.properties, attr, kind) {
                proof.push(id);
                entity
            } else {
                item
            }
        } else {
            item
        };
        let path = world.location(key)?;

        if !belief
            && proof.is_empty()
            && !q.ends_with(" now")
            && !q.ends_with(" end up")
            && !g.sources.iter().any(|s| s.starts_with("While "))
        {
            return None;
        }
        proof.extend(path.iter().map(|s| s.source));
        let places = path
            .iter()
            .map(|step| format!("{} the {}", step.relation, step.target))
            .collect::<Vec<_>>()
            .join(", ");
        let mut evidence = g.evidence(proof);
        if belief && !hidden.is_empty() {
            evidence.push_str(" I excluded the move the observer missed.");
        }
        Some((format!("{}.", super::cap(&places)), evidence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguous_or_unrelated_observers_do_not_supply_evidence() {
        let ambiguous =
            "Mia put the key in a case. Sarah put the case in a bag. She moved the bag to the car.";
        assert!(
            Scene::parse(ambiguous)
                .and_then(|s| s.answer("where is the key now"))
                .is_none()
        );
        let scene =
            Scene::parse("Ben placed the key in a bag. Rosa moved the key to the shelf.").unwrap();
        assert!(
            scene
                .answer("where would ben look first for the key if jo missed rosa moving it")
                .is_none()
        );
        assert!(
            scene
                .answer("where would ben look first for the key if he missed rosa moving it")
                .unwrap()
                .0
                .contains("bag")
        );
        assert!(
            scene
                .answer("where is the key now")
                .unwrap()
                .0
                .contains("shelf")
        );
    }
}

#[test]
fn transport_needs_evidence() {
    let s = Scene::parse("Ben put the coin in the box. Rosa moved the box to the desk.").unwrap();
    assert!(s.answer("who carried the box to the desk").is_none());
    assert!(
        Scene::parse("Ben packed the coin into the box. Rosa did not take the box to the desk.")
            .and_then(|s| s.answer("where is the coin now"))
            .is_none()
    );
}
