//! The story owns its working state. It cannot write to the user's profile.
use super::{Validator, events::Events, normalize, reading};

#[derive(Clone, Debug, Default)]
pub(super) struct Story {
    events: Events,
    exercise: super::conditions::Exercise,
    map: lexicon_cosmos::navigation::Map,
    premises: String,
    passage: Option<reading::Passage>,
    evidence: Option<String>,
}

fn opening(raw: &str) -> Option<&str> {
    let raw = raw.trim();
    let prefixes = ["suppose ", "imagine ", "assume ", "for this story, "];
    let body = prefixes.iter().find_map(|prefix| {
        raw.get(..prefix.len())?
            .eq_ignore_ascii_case(prefix)
            .then(|| raw[prefix.len()..].trim())
    })?;
    Some(body.strip_prefix("that ").unwrap_or(body))
}

pub(super) fn respond(active: &mut Option<Box<Story>>, v: &Validator, raw: &str) -> Option<String> {
    if let Some(body) = opening(raw) {
        let mut story = Story::default();
        if let Some((_, evidence)) = story.exercise.respond(body).or_else(|| super::navigation::respond(&mut story.map, body)) {
            story.evidence = Some(evidence);
        } else if let Some((answer, evidence)) = story.events.story_turn(body) {
            story.evidence = Some(evidence);
            if answer.ends_with('?') {
                *active = Some(Box::new(story));
                return Some(format!("In this story, {}", answer));
            }
        } else {
            story.passage = reading::premises(&mut story.premises, body, v, true)
                .or_else(|| reading::Passage::parse(body, v));
            if story.passage.is_none() {
                return Some("I couldn't interpret that assumption. Could you rephrase it?".into());
            }
        }
        *active = Some(Box::new(story));
        return Some("I'll keep this story separate until you say “End story”.".into());
    }
    let story = active.as_mut()?;
    let q = normalize(raw);
    match q.as_str() {
        "end story" | "end the story" | "back to reality" | "back to real life"
        | "end scenario" => {
            *active = None;
            return Some("We're back to our conversation. I discarded the story.".into());
        }
        "clear this conversation" => {
            *active = None;
            return None;
        }
        "why" | "how do you know" | "why is that" => {
            return Some(
                story
                    .evidence
                    .clone()
                    .unwrap_or_else(|| "Which part of the story do you mean?".into()),
            );
        }
        _ => {}
    }
    if let Some((answer, evidence)) = story
        .exercise
        .respond(raw)
        .or_else(|| super::navigation::respond(&mut story.map, raw))
        .or_else(|| story.events.story_turn(raw))
        .or_else(|| story.passage.as_mut()?.answer(v, raw, &q))
    {
        story.evidence = Some(evidence);
        return Some(answer);
    }
    if !super::is_interrogative(&q, raw) {
        let mut history = story.premises.clone();
        if let Some(passage) = reading::premises(&mut history, raw, v, false) {
            story.premises = history;
            story.passage = Some(passage);
            story.evidence = None;
            return Some("I'll use that in the story.".into());
        }
    }
    story.evidence = None;
    Some(
        "I can't establish that from the story. Say “End story” to return to our conversation."
            .into(),
    )
}
