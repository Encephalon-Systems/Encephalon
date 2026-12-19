//! Keep explicit causal links separate from likely explanations.
use super::super::{
    knowledge::properties,
    realize::{Mode, clause},
};
use lexicon_logos::situation::{Causes, Hypothesis, best};

#[derive(Clone, Debug)]
pub(in crate::answer) struct Chain {
    graph: Causes,
    evidence: String,
    focus: String,
}

fn key(s: &str) -> &str {
    let s = s.trim_matches([' ', ',']);
    ["a ", "an ", "the "]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s)
}
// Only split when every conjunct supplies its own causal predicate.
// "Rain and wind caused damage" has a single joint cause.
fn causal_clauses(line: &str) -> Vec<String> {
    if line.contains(" and ") {
        if let Some(parts) = lexicon_grammaticae::rephrase::event_clauses(line) {
            if parts.len() > 1
                && parts.iter().all(|c| {
                    !c.relative
                        && c.reason.is_none()
                        && (c.text.contains(" caused ") || c.text.contains(" led to "))
                })
            {
                return parts.into_iter().map(|c| c.text).collect();
            }
        }
    }
    vec![line.to_owned()]
}

/// A negated or hedged clause states no cause. Contractions ("wasn't",
/// "doesn't") count as negators too.
fn hedged(line: &str) -> bool {
    line.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’'))
        .any(|w| {
            matches!(
                w,
                "not" | "no" | "nothing" | "never" | "if" | "might" | "may" | "could" | "unless"
            ) || w.ends_with("n't")
                || w.ends_with("n’t")
        })
}

/// The (cause, effect) of one causal clause.
fn link(lower: &str) -> Option<(&str, &str)> {
    if let Some((effect, cause)) = lower
        .split_once(" because of ")
        .or_else(|| lower.split_once(" because "))
        .or_else(|| lower.split_once(" was caused by "))
    {
        Some((cause, effect))
    } else if let Some(pair) = [" caused ", " led to ", ", so "]
        .iter()
        .find_map(|p| lower.split_once(p))
    {
        Some(pair)
    } else {
        lower.strip_prefix("because ").and_then(|s| s.split_once(", "))
    }
}

impl Chain {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        let mut graph = Causes::default();
        let mut focus = String::new();
        for line in raw
            .split_terminator('.')
            .map(str::trim)
            .flat_map(causal_clauses)
        {
            let lower = line.to_lowercase();
            if hedged(&lower) {
                continue;
            }
            // "The storm caused flooding, so the road closed." is two links:
            // read the first clause on its own, then chain its effect to
            // what follows ", so ".
            let (clause, then) = match lower.split_once(", so ") {
                Some((first, rest)) if link(first).is_some() => (first, Some(rest)),
                _ => (lower.as_str(), None),
            };
            let Some((cause, effect)) = link(clause) else {
                continue;
            };
            let cause = if matches!(cause, "this" | "that" | "it") {
                focus.as_str()
            } else {
                key(cause)
            };
            if cause.is_empty() || effect.is_empty() {
                continue;
            }
            graph.record(cause, key(effect));
            focus = key(effect).into();
            if let Some(next) = then.map(key).filter(|n| !n.is_empty()) {
                graph.record(&focus, next);
                focus = next.into();
            }
        }
        (!graph.is_empty()).then(|| Self {
            graph,
            evidence: raw.into(),
            focus,
        })
    }

    pub(super) fn answer(&mut self, q: &str) -> Option<(String, String)> {
        let (event, forward, all) = if let Some(s) = q.strip_prefix("what caused ") {
            (s, false, false)
        } else if let Some(s) = q.strip_prefix("what ultimately caused ") {
            (s, false, true)
        } else if let Some(s) = q
            .strip_prefix("what did ")
            .and_then(|x| x.strip_suffix(" cause"))
        {
            (s, true, false)
        } else if let Some(s) = q.strip_prefix("what happened because of ") {
            (s, true, true)
        } else if let Some(s) = q
            .strip_prefix("why was ")
            .or_else(|| q.strip_prefix("why were "))
        {
            let be = if q.starts_with("why was ") {
                "was"
            } else {
                "were"
            };
            // The subject can be several words ("the front window"), so try
            // each place the verb could go and keep one the passage records.
            let k = key(s);
            let events: Vec<String> = k
                .match_indices(' ')
                .map(|(i, _)| format!("{} {be} {}", &k[..i], &k[i + 1..]))
                .collect();
            let event = events
                .iter()
                .find(|e| !self.graph.related(e, false, false).is_empty())
                .or(events.first())?;
            return self.answer(&format!("what caused {event}"));
        } else if let Some((a, b)) = q.strip_prefix("did ").and_then(|s| s.split_once(" cause ")) {
            let causes = self.graph.related(key(a), true, true);
            let reply = if causes.contains(&key(b)) {
                "Yes, the passage links them."
            } else {
                "The passage doesn't establish that link."
            };
            return Some((reply.into(), self.evidence.clone()));
        } else {
            return None;
        };
        let event = if matches!(event, "that" | "it" | "this") {
            self.focus.as_str()
        } else {
            key(event)
        };
        let results = self.graph.related(event, forward, all);
        let reply = match results.as_slice() {
            [] => "The passage doesn't give that connection.".into(),
            [one] => {
                self.focus = one.to_string();
                format!("{}.", super::cap(one))
            }
            _ => format!(
                "{}.",
                super::cap(&results.join(if forward { "; then " } else { "; earlier, " }))
            ),
        };
        Some((reply, self.evidence.clone()))
    }
}

#[derive(Clone, Debug)]
pub(in crate::answer) struct Mystery {
    evidence: String,
    guesses: Vec<Hypothesis<(String, String, String)>>,
}

impl Mystery {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        let lower = raw.to_lowercase();
        if !lower.contains("empty ") {
            return None;
        }
        let mut lines = raw.split_terminator('.').map(str::trim);
        let first = lines.next()?.to_lowercase();
        let (_, container) = first.split_once("empty ")?;
        if first.contains("not empty") || first.contains("wasn't empty") {
            return None;
        }
        let food = properties("usual_contents", container).into_iter().next()?;
        let verb = properties("trace_action", &food).into_iter().next()?;
        let traces = properties("possible_trace", &food);
        let mut guesses = Vec::new();
        for line in lines {
            let text = line.to_lowercase();
            let words: Vec<_> = text.split_whitespace().collect();
            // Read the words, not the raw line: "No crumbs were …" has no
            // space before its negator.
            if words.iter().any(|w| {
                let w = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’');
                matches!(w, "no" | "not" | "never") || w.ends_with("n't") || w.ends_with("n’t")
            }) {
                continue;
            }
            let Some(trace) = traces.iter().find(|t| words.contains(&t.as_str())) else {
                continue;
            };
            let contact = match verb.as_str() {
                "eat" | "drink" => ["mouth", "lips", "chin", "face", "shirt"]
                    .iter()
                    .any(|w| words.contains(w)),
                _ => ["hands", "shirt", "clothes"]
                    .iter()
                    .any(|w| words.contains(w)),
            };
            if !contact {
                continue;
            }
            let subject = if text.starts_with("her ") || text.starts_with("his ") {
                // No role word: this line names nobody, but the others may.
                let Some(role) = words.iter().position(|w| {
                    matches!(*w, "brother" | "sister" | "friend" | "father" | "mother")
                }) else {
                    continue;
                };
                line.split_whitespace()
                    .take(role + 1)
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                line.split_whitespace().next()?.to_owned()
            };
            if !subject.starts_with(char::is_uppercase)
                || matches!(subject.as_str(), "The" | "He" | "She" | "It")
            {
                continue;
            }
            let mut clues =
                std::collections::BTreeSet::from([format!("empty {container}"), trace.clone()]);
            if text.contains("looked away") || text.contains("hid ") {
                clues.insert("avoidance".into());
            }
            let who = subject.to_lowercase();
            let contradicted = ["did not", "didn't", "never"]
                .iter()
                .any(|neg| lower.contains(&format!("{who} {neg} {verb}")));
            // One person named in several clue lines is one suspect.
            if let Some(same) = guesses
                .iter_mut()
                .find(|h: &&mut Hypothesis<(String, String, String)>| h.conclusion.0 == subject)
            {
                same.clues.extend(clues);
                same.contradicted |= contradicted;
            } else {
                guesses.push(Hypothesis {
                    conclusion: (subject, verb.clone(), food.clone()),
                    clues,
                    contradicted,
                });
            }
        }
        Some(Self {
            evidence: raw.into(),
            guesses: best(guesses),
        })
    }
    pub(super) fn answer(&self, q: &str) -> Option<(String, String)> {
        let answer = match q {
            "what probably happened"
            | "what might have happened"
            | "what happened"
            | "what can you infer" => match self.guesses.as_slice() {
                [one] => {
                    let (person, verb, item) = &one.conclusion;
                    clause(
                        person,
                        verb,
                        &format!("the {item}"),
                        if one.clues.len() > 2 {
                            Mode::Probable
                        } else {
                            Mode::Possible
                        },
                    )
                }
                [] => "There isn't enough evidence to tell what happened.".into(),
                _ => "Several people fit the clues. I can't tell which one it was.".into(),
            },
            "are you sure" | "is that certain" => {
                "No. Those clues don't prove what happened.".into()
            }
            "what else could have happened" => {
                "Someone else could have emptied the container.".into()
            }
            _ => return None,
        };
        Some((
            answer,
            format!("{} Those are clues, not proof.", self.evidence),
        ))
    }
}
