//! Retrieve evidence from dense prose without tagging every clause up front.
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub(super) struct Document {
    lines: Vec<(String, HashSet<String>)>,
    focus: Option<String>,
}

fn terms(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            w.len() >= 3
                && !matches!(
                    *w,
                    "the"
                        | "was"
                        | "were"
                        | "are"
                        | "has"
                        | "have"
                        | "had"
                        | "for"
                        | "and"
                        | "with"
                        | "from"
                        | "that"
                        | "this"
                        | "what"
                        | "when"
                        | "where"
                        | "who"
                        | "which"
                        | "why"
                        | "how"
                        | "many"
                        | "did"
                        | "does"
                        | "year"
                        | "its"
                        | "their"
                        | "his"
                        | "her"
                        | "she"
                        | "they"
                        | "into"
                        | "about"
                )
        })
        .map(|w| {
            w.strip_suffix("ed")
                .filter(|s| s.len() >= 4)
                .unwrap_or(w)
                .to_owned()
        })
        .collect()
}

const ACTIONS: &[&str] = &[
    "founded",
    "built",
    "opened",
    "created",
    "established",
    "designed",
    "invented",
    "published",
    "written",
];

fn attribution(line: &str) -> Option<(&str, &str, &str, &str)> {
    let (subject, rest) = line.trim_end_matches('.').split_once(" was ")?;
    let (action, rest) = rest.split_once(" by ")?;
    let (agent, year) = rest.rsplit_once(" in ")?;
    if !ACTIONS.contains(&action)
        || subject.is_empty()
        || year.len() != 4
        || !year.bytes().all(|b| b.is_ascii_digit())
        || !(1..=5).contains(&agent.split_whitespace().count())
        || !agent.split_whitespace().all(|w| {
            w.starts_with(char::is_uppercase) && w.chars().all(|c| c.is_alphabetic() || c == '-')
        })
    {
        return None;
    }
    Some((subject, action, agent, year))
}

impl Document {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        let explicit = super::explicit_passage(raw);
        let raw = explicit.unwrap_or(raw);
        // Leave sequences of short event statements to the time-aware readers.
        if explicit.is_none() && !raw.contains(" by ") && (raw.len() < 384 || !raw.trim_end_matches('.').contains('.')) {
            return None;
        }
        let lines = super::sentences(raw);
        let dense = lines.len() >= 2
            && raw.len() >= 384
            && lines.iter().any(|s| s.split_whitespace().count() >= 18);
        if lines.is_empty() || (explicit.is_none() && !dense && !lines.iter().all(|s| attribution(s).is_some())) {
            return None;
        }
        Some(Self {
            focus: None,
            lines: lines
                .into_iter()
                .map(|line| {
                    let keys = terms(&line);
                    (line, keys)
                })
                .collect(),
        })
    }

    pub(super) fn answer(&mut self, q: &str) -> Option<(String, String)> {
        let previous = self.focus.take();
        if let Some((subject, answer, evidence)) = self.attributed(q, previous.as_deref()) {
            self.focus = Some(subject);
            return Some((answer, evidence));
        }
        if let Some((subject, answer, evidence)) = self.place_or_date(q, previous.as_deref()) {
            self.focus = Some(subject);
            return Some((answer, evidence));
        }
        self.retrieve(q)
    }

    fn attributed(&self, q: &str, previous: Option<&str>) -> Option<(String, String, String)> {
        let (who, action, subject) = if let Some(rest) = q.strip_prefix("who ") {
            let (verb, name) = rest.split_once(' ')?;
            (true, if verb == "wrote" { "written" } else { verb }, name)
        } else {
            let rest = q
                .strip_prefix("when was ")
                .or_else(|| q.strip_prefix("in what year was "))?;
            let (name, verb) = rest.rsplit_once(' ')?;
            (false, verb, name)
        };
        let subject = if subject == "it" { previous? } else { subject };
        let mut hits = self.lines.iter().filter_map(|(line, _)| {
            let (name, verb, agent, year) = attribution(line)?;
            (name.to_lowercase() == subject && verb == action)
                .then_some((line, if who { agent } else { year }))
        });
        let (line, answer) = hits.next()?;
        if hits.any(|(_, other)| other != answer) {
            return Some((
                subject.into(),
                "The passage gives conflicting answers.".into(),
                "More than one answer matches that subject and action.".into(),
            ));
        }
        Some((
            subject.into(),
            answer.into(),
            format!("The passage says “{line}”"),
        ))
    }

    // Bind "it" only after an unambiguous answer with the same subject.
    fn place_or_date(&self, q: &str, previous: Option<&str>) -> Option<(String, String, String)> {
        let (kind, rest) = q.split_once(" was ")?;
        if !matches!(kind, "where" | "when") {
            return None;
        }
        let (subject, verb) = rest.rsplit_once(' ')?;
        if !matches!(
            verb,
            "built" | "founded" | "opened" | "established" | "created" | "born"
        ) {
            return None;
        }
        let subject = if subject == "it" { previous? } else { subject };
        let prefix = format!("{subject} was {verb} in ");
        let mut lines = self
            .lines
            .iter()
            .filter(|(line, _)| line.to_lowercase().starts_with(&prefix));
        let (line, _) = lines.next()?;
        if lines.next().is_some() {
            return None;
        }
        let rest = line.get(prefix.len()..)?.trim_end_matches('.');
        let (place, year) = rest.rsplit_once(" in ")?;
        if year.len() != 4
            || !year.bytes().all(|c| c.is_ascii_digit())
            || !(1..=5).contains(&place.split_whitespace().count())
            || !place.split_whitespace().all(|word| {
                word.starts_with(char::is_uppercase)
                    && word.chars().all(|c| c.is_alphabetic() || c == '-')
            })
        {
            return None;
        }
        let answer = if kind == "where" { place } else { year };
        Some((
            subject.to_owned(),
            answer.to_owned(),
            format!("The passage says “{line}”"),
        ))
    }

    fn retrieve(&self, q: &str) -> Option<(String, String)> {
        let keys = terms(q);
        if keys.is_empty() {
            return None;
        }
        let mut scores: Vec<_> = self
            .lines
            .iter()
            .map(|(line, words)| (keys.intersection(words).count(), line))
            .collect();
        scores.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        let (score, line) = scores[0];
        if score < 2 || score * 3 < keys.len() || scores.get(1).is_some_and(|next| next.0 == score)
        {
            return None;
        }
        let evidence = format!("The passage says “{line}”");
        let lower = line.to_lowercase();
        // "A mineral, called quartz, ..." supplies an explicit name. Keep
        // the original spelling and require the same head noun and context.
        let positive = !lower.split_whitespace().any(|w| {
            matches!(
                w.trim_matches(|c: char| !c.is_alphabetic()),
                "not" | "never" | "no" | "but"
            ) || w.ends_with("n't")
                || w.ends_with("n’t")
        });
        if score == keys.len() && positive && !keys.contains("not") {
            let head = q
                .strip_prefix("what ")
                .or_else(|| q.strip_prefix("which "))
                .and_then(|s| s.split_whitespace().next());
            if let Some(name) = head.and_then(|head| appositive(line, head)) {
                return Some((name.to_string(), evidence));
            }
            let date = [
                "when ",
                "what year ",
                "in what year ",
                "in which year ",
                "which year ",
            ]
            .iter()
            .any(|prefix| q.starts_with(prefix));
            if date && !lower.contains(" and ") {
                let years: Vec<_> = lower
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|w| w.len() == 4 && matches!(w.parse::<u16>(), Ok(1000..=2999)))
                    .collect();
                if let [year] = years.as_slice() {
                    if ["in ", "during "]
                        .iter()
                        .any(|p| lower.contains(&format!("{p}{year}")))
                    {
                        return Some((year.to_string(), evidence));
                    }
                }
            }
        }
        Some((
            format!("The closest sentence I found is “{line}”"),
            format!(
                "That sentence matches {score} of the {} key terms in your question.",
                keys.len()
            ),
        ))
    }
}

fn appositive<'a>(line: &'a str, head: &str) -> Option<&'a str> {
    let parts: Vec<_> = line.split(',').map(str::trim).collect();
    let mut matches = parts.windows(3).filter_map(|parts| {
        if !parts[0]
            .split_whitespace()
            .last()?
            .eq_ignore_ascii_case(head)
        {
            return None;
        }
        let name = parts[1]
            .strip_prefix("called ")
            .or_else(|| parts[1].strip_prefix("named "))?;
        (name.split_whitespace().count() <= 5 && !name.is_empty()).then_some(name)
    });
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}
