//! Retrieve evidence from dense prose without tagging every clause up front.
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub(super) struct Document(Vec<(String, HashSet<String>)>);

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

impl Document {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        // Leave sequences of short event statements to the time-aware readers.
        if raw.len() < 384 {
            return None;
        }
        let lines = super::sentences(raw);
        if lines.len() < 2 || !lines.iter().any(|s| s.split_whitespace().count() >= 18) {
            return None;
        }
        Some(Self(
            lines
                .into_iter()
                .map(|line| {
                    let keys = terms(&line);
                    (line, keys)
                })
                .collect(),
        ))
    }

    pub(super) fn answer(&self, q: &str) -> Option<(String, String)> {
        let keys = terms(q);
        if keys.is_empty() {
            return None;
        }
        let mut scores: Vec<_> = self
            .0
            .iter()
            .map(|(line, words)| (keys.intersection(words).count(), line))
            .collect();
        scores.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        let (score, line) = scores[0];
        if score < 2 || score * 3 < keys.len() || scores[1].0 == score {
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
