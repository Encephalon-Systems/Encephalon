//! Extractive reading. Keep source wording, sentence order and evidence indices.
use std::collections::{BTreeMap, BTreeSet};

fn terms(text: &str) -> BTreeSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| {
            s.len() > 2
                && !matches!(
                    *s,
                    "the"
                        | "and"
                        | "was"
                        | "were"
                        | "with"
                        | "from"
                        | "this"
                        | "that"
                        | "they"
                        | "her"
                        | "his"
                        | "their"
                        | "its"
                        | "for"
                        | "had"
                        | "has"
                        | "are"
                        | "but"
                        | "then"
                        | "when"
                        | "she"
                        | "into"
                        | "about"
                        | "not"
                        | "can"
                        | "could"
                        | "would"
                )
        })
        .map(str::to_owned)
        .collect()
}

pub fn extract(lines: &[String], query: &str) -> Option<(String, String)> {
    if !(2..=256).contains(&lines.len()) {
        return None;
    }
    let summary = matches!(
        query,
        "summarize the passage"
            | "give me a summary"
            | "sum up the passage"
            | "summarize this story"
            | "give me a summary of the story"
            | "summarize the story"
            | "what is the passage about"
    );
    let target = [
        "show evidence for ",
        "show me evidence for ",
        "which sentences mention ",
        "look for ",
        "focus on ",
    ]
    .iter()
    .find_map(|p| query.strip_prefix(p));
    if !summary && target.is_none() {
        return None;
    }
    let keys: Vec<_> = lines.iter().map(|s| terms(s)).collect();
    let mut picks = Vec::new();
    if let Some(topic) = target {
        let wanted = terms(topic);
        if !wanted.is_empty() {
            picks.extend(
                keys.iter()
                    .enumerate()
                    .filter(|(_, k)| wanted.is_subset(k))
                    .take(3)
                    .map(|(i, _)| i),
            );
        }
        if picks.is_empty() {
            return Some((
                format!(
                    "I couldn't find a sentence mentioning “{topic}”. Try “look for” followed by another term."
                ),
                "I looked for the requested content words together in one sentence.".into(),
            ));
        }
    } else {
        let mut counts = BTreeMap::new();
        for key in keys.iter().flatten() {
            *counts.entry(key).or_insert(0usize) += 1;
        }
        // Anchor on repeated terms, then prefer a distinct supporting detail.
        let score = |i: usize| keys[i].iter().map(|w| counts[w] - 1).sum::<usize>();
        let first = (0..lines.len()).max_by_key(|&i| (score(i), std::cmp::Reverse(i)))?;
        if score(first) == 0 {
            return Some((
                "I can't identify a shared topic. Try “focus on” followed by a topic.".into(),
                "The sentences share no significant words.".into(),
            ));
        }
        picks.push(first);
        if let Some(second) = (0..lines.len())
            .filter(|&i| !keys[i].is_disjoint(&keys[first]) && !keys[i].is_subset(&keys[first]))
            .max_by_key(|&i| {
                (
                    keys[i].intersection(&keys[first]).count(),
                    std::cmp::Reverse(i.abs_diff(first)),
                    score(i),
                    keys[i].difference(&keys[first]).count(),
                    std::cmp::Reverse(i),
                )
            })
        {
            picks.push(second);
        }
        picks.sort_unstable();
    }
    let excerpts = picks
        .iter()
        .map(|&i| lines[i].as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let ids = picks
        .iter()
        .map(|i| (i + 1).to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Some((
        excerpts,
        format!("I quoted the passage directly. Source sentence numbers: {ids}."),
    ))
}
