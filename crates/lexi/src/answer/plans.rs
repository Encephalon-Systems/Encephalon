//! Ground questions in the user's plans without learning guesses as facts.
use lexicon_dialogos::{Plan, Plans};
use lexicon_grammaticae::rephrase::{activity_phrase, interrupted_plan};

pub(super) fn perspective(text: &str) -> String {
    text.split_whitespace()
        .map(|w| match w {
            "i" => "you",
            "my" => "your",
            "me" => "you",
            "i'm" => "you're",
            "you" => "I",
            "your" => "my",
            _ => w,
        })
        .collect::<Vec<_>>()
        .join(" ")
        .replace("you was ", "you were ")
}

pub(super) fn respond(plans: &mut Plans, input: &str, pending: bool) -> Option<String> {
    let line = super::normalize(input).replace('’', "'");
    if !input.contains('?') {
        if let Some((action, event, explicit)) = interrupted_plan(&line) {
            let action = activity_phrase(action);
            let hint = lexicon_logos::plausible_obstacle(action, event);
            if !explicit && !hint {
                plans.previous = plans.current.take();
                return Some(format!("Did you still manage to {}?", perspective(action)));
            }
            let event = match event {
                "it started pouring" | "it was pouring" => "it was raining heavily",
                _ => event,
            };
            plans.mention(Plan {
                action: action.into(),
                event: event.into(),
                confirmed: explicit,
                alternative: None,
            });
            return Some(if explicit {
                format!(
                    "You didn't {} because {}.",
                    perspective(action),
                    perspective(event)
                )
            } else {
                format!(
                    "Did you change your plan to {} because {}?",
                    perspective(action),
                    perspective(event)
                )
            });
        }
        if pending
            && plans.current.as_ref().is_some_and(|p| !p.confirmed)
            && matches!(
                line.as_str(),
                "no" | "nope" | "no i didn't" | "no, i didn't"
            )
        {
            plans.current = plans.previous.take();
            return Some("Thanks for correcting me. What happened instead?".into());
        }
        if pending {
            let plan = plans.current.as_mut()?;
            let (yes, rest) = line.split_once(", ").unwrap_or((&line, ""));
            let agrees = matches!(yes, "yes" | "yeah" | "yep" | "that's right" | "correct");
            if !plan.confirmed && agrees && rest.is_empty() {
                plan.confirmed = true;
                plans.pending = true;
                return Some("What did you do instead?".into());
            }
            if agrees || plan.confirmed {
                let text = if agrees { rest } else { &line };
                let alternative = text
                    .strip_prefix("so ")
                    .unwrap_or(text)
                    .strip_prefix("i ")?
                    .strip_suffix(" instead")?;
                if !alternative.is_empty()
                    && alternative.len() <= 100
                    && alternative.chars().all(|c| c.is_alphabetic() || c == ' ')
                    && !alternative
                        .split_whitespace()
                        .any(|w| matches!(w, "not" | "never" | "maybe"))
                {
                    plan.confirmed = true;
                    plan.alternative = Some(alternative.into());
                    return Some(
                        if let Some(object) = alternative.strip_prefix("watched a ") {
                            format!("What {object} did you watch?")
                        } else {
                            "How did that go?".into()
                        },
                    );
                }
            }
        }
    }
    if line == "what did i do instead" {
        return Some(format!(
            "You {}.",
            perspective(plans.current.as_ref()?.alternative.as_deref()?)
        ));
    }
    let reference = [
        "why didn't i ",
        "why couldn't i ",
        "why did i not ",
        "what stopped me from ",
        "why did i skip ",
    ]
    .iter()
    .find_map(|p| line.strip_prefix(p))?;
    let plan = plans.resolve(activity_phrase(reference))?;
    let event = perspective(&plan.event);
    Some(lexicon_logos::explain_obstacle(&event, plan.confirmed))
}

pub(super) fn clarify(plans: &Plans, q: &str, choosing: bool, ask: &mut bool) -> Option<String> {
    let current = plans.current.as_ref()?;
    let explain = |p: &Plan| lexicon_logos::explain_obstacle(&perspective(&p.event), p.confirmed);
    if matches!(
        q,
        "why did i change my plans" | "why did i change my mind" | "what got in the way"
    ) {
        if let Some(earlier) = &plans.previous {
            if current.action != earlier.action {
                *ask = true;
                return Some(format!(
                    "Do you mean the earlier plan to {} or the latest one to {}?",
                    perspective(&earlier.action),
                    perspective(&current.action)
                ));
            }
        }
        return Some(explain(current));
    }
    if choosing {
        let earlier = plans.previous.as_ref()?;
        return match activity_phrase(q) {
            "the earlier one" | "the first one" | "the former" => Some(explain(earlier)),
            "the latest one" | "the second one" | "the latter" => Some(explain(current)),
            action if action == earlier.action => Some(explain(earlier)),
            action if action == current.action => Some(explain(current)),
            _ => None,
        };
    }
    None
}
