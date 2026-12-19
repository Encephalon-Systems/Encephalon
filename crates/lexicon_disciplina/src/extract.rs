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

/// Require an obstacle, a response and a successful outcome in order.
pub fn theme(lines: &[String]) -> Option<(&'static str, Vec<usize>)> {
    // Two people attempt a task alone and complete the same task together.
    for (i, pair) in lines.windows(2).enumerate() {
        let first = pair[0].trim_end_matches('.').to_lowercase();
        let next = pair[1].trim_end_matches('.').to_lowercase();
        if let Some((actor, task)) = first.split_once(" could not ") {
            if let Some(task) = task.strip_suffix(" alone") {
                let start = format!("{actor} and ");
                if let Some((partner, goal)) = next
                    .strip_prefix(&start)
                    .and_then(|s| s.split_once(" worked together to "))
                {
                    if task == goal
                        && !task.is_empty()
                        && partner != actor
                        && partner.split_whitespace().count() == 1
                    {
                        return Some(("Working together can help solve a problem", vec![i, i + 1]));
                    }
                }
            }
        }
    }
    let mut obstacle = None;
    let mut response = None;
    let mut actor = None;
    for (i, line) in lines.iter().enumerate() {
        let low = line.trim_end_matches('.').to_lowercase();
        let Some((who, rest)) = low.split_once(' ') else {
            continue;
        };
        if rest
            .split_whitespace()
            .any(|w| matches!(w, "not" | "never" | "might" | "maybe" | "could" | "if"))
        {
            continue;
        }
        if ["failed", "lost", "made a mistake", "missed"]
            .iter()
            .any(|p| rest == *p || rest.starts_with(&format!("{p} ")))
        {
            actor = Some(who.to_owned());
            obstacle = Some(i);
            response = None;
        } else if actor.as_deref() == Some(who) {
            if [
                "tried again",
                "kept practicing",
                "kept trying",
                "practiced every day",
            ]
            .contains(&rest)
            {
                response = Some(i);
            } else if [
                "finally succeeded",
                "succeeded",
                "finally won",
                "won",
                "reached the goal",
            ]
            .contains(&rest)
            {
                return Some((
                    "Persistence can lead to success",
                    vec![obstacle?, response?, i],
                ));
            }
        }
    }
    None
}

/// Prefer an actual topic sentence backed by at least two distinct details.
pub fn main_idea(lines: &[String]) -> Option<(String, Vec<usize>)> {
    let keys: Vec<_> = lines.iter().map(|s| terms(s)).collect();
    let mut candidates = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        if key.len() < 2 {
            continue;
        }
        let details: Vec<_> = keys
            .iter()
            .enumerate()
            .filter(|(j, k)| i != *j && !key.is_disjoint(k) && !k.is_subset(key))
            .map(|(j, _)| j)
            .collect();
        let covered = key
            .iter()
            .filter(|w| details.iter().any(|&j| keys[j].contains(*w)))
            .count();
        if details.len() >= 2 && covered >= 2 {
            candidates.push(((details.len(), covered), i, details));
        }
    }
    candidates.sort_by_key(|row| row.0);
    let (score, i, details) = candidates.pop()?;
    if candidates.last().is_some_and(|row| row.0 == score) {
        return None;
    }
    Some((
        lines[i].clone(),
        std::iter::once(i)
            .chain(details.into_iter().take(2))
            .collect(),
    ))
}

/// Index numbered paragraphs without merging documents when numbering
/// restarts. Unnumbered prose remains one block. Preserve sentence IDs.
pub fn paragraph_ids(lines: &[String]) -> Vec<(usize, usize)> {
    let (mut document, mut paragraph) = (0, 0);
    lines
        .iter()
        .map(|s| {
            if let Some(n) = s
                .split_whitespace()
                .next()
                .and_then(|w| w.trim_end_matches('.').parse::<usize>().ok())
            {
                if n == 1 && paragraph != 0 {
                    document += 1;
                }
                if (1..=256).contains(&n) {
                    paragraph = n;
                }
            }
            (document, paragraph)
        })
        .collect()
}

/// Keep one witness per paragraph, including an early and late example.
/// A repeated sentence is not independent corroboration.
pub fn distributed(lines: &[String], blocks: &[(usize, usize)], ids: &[usize]) -> Vec<usize> {
    let mut seen = BTreeSet::new();
    let mut groups = BTreeMap::new();
    for &i in ids {
        let (doc, para) = blocks[i];
        let text = lines[i]
            .trim_start_matches(|c: char| c.is_ascii_digit() || c.is_whitespace())
            .to_lowercase();
        if para != 0 && seen.insert((doc, text)) {
            groups
                .entry(doc)
                .or_insert_with(BTreeMap::new)
                .entry(para)
                .or_insert(i);
        }
    }
    let mut winners = groups.values().filter(|g| g.len() >= 3);
    let Some(group) = winners.next() else {
        return vec![];
    };
    if winners.next().is_some() {
        return vec![];
    }
    let rows: Vec<_> = group.values().copied().collect();
    vec![rows[0], rows[rows.len() / 2], rows[rows.len() - 1]]
}
