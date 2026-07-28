// src/answer/thinking.rs - Conversational access to reasoning and planning.
//
// recall.rs gave Lexi a voice for MEMORY (remember / what do you know / forget).
// This gives it one for the other two: questions that need an inference, a
// traversal of the concept graph, or a plan.
//
// Every reply here states its GROUNDS, not just its conclusion. "Yes — gizmo is
// a dog, which is an animal" is worth far more than "yes": it is checkable, and
// when the taxonomy is wrong it shows exactly where. That is the whole reason
// src/reasoning carries derivations, and it would be wasted if the
// conversational layer threw them away.
//
// UNKNOWN IS SAID OUT LOUD. The reasoner distinguishes "contradicted" from "not
// known", and so does the phrasing here — "I don't know either way" rather than
// a bare no. Collapsing the two at the last step would undo the care taken to
// keep the verdict three-valued.

use super::mind::Mind;
use crate::planning::knowledge::plan_to_settle;

/// Strip a question wrapper, returning what follows.
fn after<'a>(s: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    for p in prefixes {
        if let Some(rest) = s.strip_prefix(p) {
            return Some(rest.trim().trim_end_matches(['.', '!', '?']).trim());
        }
    }
    None
}

/// Drop a leading article so "a dog" and "dog" reach the same concept.
fn bare(s: &str) -> &str {
    for a in ["a ", "an ", "the "] {
        if let Some(rest) = s.strip_prefix(a) {
            return rest.trim();
        }
    }
    s.trim()
}

/// Split "X and Y" / "X to Y" into two concepts.
fn pair<'a>(s: &'a str, seps: &[&str]) -> Option<(&'a str, &'a str)> {
    for sep in seps {
        if let Some(at) = s.find(sep) {
            let a = bare(s[..at].trim());
            let b = bare(s[at + sep.len()..].trim());
            if !a.is_empty() && !b.is_empty() {
                return Some((a, b));
            }
        }
    }
    None
}

/// Handle a reasoning/planning turn, or None to let the pipeline continue.
pub fn respond(mind: &Mind, lower: &str) -> Option<String> {
    let s = lower.trim().trim_end_matches(['.', '!', '?']).trim();

    // ---- is X a Y? --------------------------------------------------------
    if let Some(rest) = after(s, &["is ", "are "]) {
        if let Some((subject, category)) = pair(rest, &[" a ", " an ", " kind of "]) {
            let verdict = mind.reasoner().is_a(bare(subject), category);
            return Some(verdict.explain());
        }
    }

    // ---- how are X and Y related? -----------------------------------------
    if let Some(rest) = after(
        s,
        &["how are ", "how is ", "how does "],
    ) {
        let rest = rest
            .trim_end_matches(" related")
            .trim_end_matches(" connected")
            .trim();
        if let Some((a, b)) = pair(rest, &[" and ", " relate to ", " related to "]) {
            return Some(match mind.reasoner().how_related(a, b) {
                Some(path) if path.is_empty() => format!("{a} and {b} are the same thing."),
                Some(path) => format!("{}.", path.explain()),
                None => format!("I can't find a connection between {a} and {b}."),
            });
        }
    }

    // ---- what do X and Y have in common? ----------------------------------
    if let Some(rest) = after(s, &["what do ", "what does "]) {
        let rest = rest
            .trim_end_matches(" have in common")
            .trim_end_matches(" share")
            .trim();
        if let Some((a, b)) = pair(rest, &[" and "]) {
            return Some(match mind.reasoner().generalize(a, b) {
                Some(c) => format!("Both {a} and {b} are kinds of {c}."),
                None => format!("I can't see anything {a} and {b} have in common."),
            });
        }
    }

    // ---- how would you find out about X? ----------------------------------
    if let Some(topic) = after(
        s,
        &[
            "how would you find out about ",
            "how would you answer about ",
            "how would you learn about ",
        ],
    ) {
        let topic = bare(topic);
        // Planning about a topic is phrased as settling a question about it, so
        // the plan reports the route rather than a bare capability list.
        return Some(
            match crate::planning::knowledge::plan_to_learn(topic, mind.memory(), mind.graph()) {
                Ok(plan) => format!("Here's how I'd go about it: {}", plan.explain()),
                Err(e) => e.explain(),
            },
        );
    }

    // ---- how would you decide whether X is a Y? ---------------------------
    if let Some(rest) = after(
        s,
        &["how would you decide whether ", "how would you tell whether "],
    ) {
        if let Some((subject, category)) = pair(rest, &[" is a ", " is an "]) {
            return Some(
                match plan_to_settle(bare(subject), category, mind.memory(), mind.graph()) {
                    Ok(plan) => format!("Here's how I'd go about it: {}", plan.explain()),
                    Err(e) => e.explain(),
                },
            );
        }
    }

    None
}
