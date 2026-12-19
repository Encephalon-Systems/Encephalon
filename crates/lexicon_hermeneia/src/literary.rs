//! Rank competing interpretations of a named character's feelings.
use super::{Lexicon, context::Answer, discourse};
use lexicon_dialogos::feeling_cue;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Clues {
    direct: bool,
    indirect: BTreeSet<String>,
    paraphrase: bool,
    denied: bool,
    ids: Vec<usize>,
}

impl Clues {
    fn score(&self) -> f32 {
        let features = [
            self.direct as u8,
            self.indirect.len().min(3) as u8,
            self.denied as u8,
            self.paraphrase as u8,
        ];
        super::preference(features)
    }
    fn eligible(&self) -> bool {
        !self.denied && (self.direct || self.paraphrase || self.indirect.len() >= 2)
    }
}

pub fn actor(q: &str) -> Option<&str> {
    let who = q
        .strip_prefix("how did ")
        .or_else(|| q.strip_prefix("how does "))?;
    let name = who
        .strip_suffix(" most likely feel")
        .or_else(|| who.strip_suffix(" feel"))?;
    (!name.is_empty() && name.chars().all(char::is_alphabetic)).then_some(name)
}

pub fn feeling(lex: &Lexicon, lines: &[String], name: &str) -> Option<Answer> {
    let graph = discourse(lex, lines);
    let mut options = BTreeMap::<&str, Clues>::new();
    for (i, (line, p)) in lines.iter().zip(graph.sentences).enumerate() {
        if line.ends_with('?') || !p.terms.first().is_some_and(|t| t == name) {
            continue;
        }
        let lower = line.trim_end_matches(['.', '!']).to_lowercase();
        let Some((subject, predicate)) = lower.split_once(' ') else {
            continue;
        };
        if subject != name && p.antecedent.is_none() {
            continue;
        }
        let positive = predicate
            .replace("wasn't ", "was ")
            .replace("wasn’t ", "was ")
            .replace("isn't ", "is ")
            .replace(" not ", " ")
            .replace(" never ", " ");
        let Some((label, direct)) = feeling_cue(&positive) else {
            continue;
        };
        let clues = options.entry(label).or_default();
        if positive != predicate {
            clues.denied = true;
            continue;
        }
        if direct {
            if predicate.split_whitespace().last() == Some(label) {
                clues.direct = true;
            } else {
                clues.paraphrase = true;
            }
        } else if !clues.indirect.insert(predicate.to_owned()) {
            continue;
        }
        clues.ids.extend(p.antecedent);
        clues.ids.push(i);
    }
    // A later denial invalidates a claim even if positive cues outnumber it.
    if options
        .values()
        .any(|c| c.denied && (c.direct || c.paraphrase))
    {
        return None;
    }
    let mut ranked: Vec<_> = options.iter().filter(|(_, c)| c.eligible()).collect();
    ranked.sort_by(|a, b| b.1.score().total_cmp(&a.1.score()));
    let &(label, best) = ranked.first()?;
    if ranked.iter().skip(1).any(|(_, other)| {
        best.score() - other.score() < 1.0
            || ((best.direct || best.paraphrase) && (other.direct || other.paraphrase))
    }) {
        return None;
    }
    let mut ids = best.ids.clone();
    ids.sort_unstable();
    ids.dedup();
    let reason = format!(
        "The strongest reading for {} is {label}. {}",
        lexicon_grammaticae::utils::capitalize(name),
        ids.iter()
            .take(4)
            .map(|i| format!("Sentence {} says “{}”", i + 1, lines[*i]))
            .collect::<Vec<_>>()
            .join(" ")
    );
    Some(Answer {
        text: label.to_string(),
        reason,
        ids,
    })
}

pub fn matches_choice(q: &str, text: &str, option: &str) -> bool {
    let answer = option.trim_end_matches('.').to_lowercase();
    if let Some(name) = actor(q) {
        let value = answer.strip_prefix(&format!("{name} ")).unwrap_or(&answer);
        let pred = if value.split_whitespace().count() == 1 {
            format!("felt {value}")
        } else {
            value.to_owned()
        };
        return feeling_cue(&pred).is_some_and(|(label, direct)| direct && label == text);
    }
    match text {
        "Persistence can lead to success" => matches!(
            answer.as_str(),
            "persistence"
                | "perseverance"
                | "keep trying even after a setback"
                | "hard work can pay off"
                | "never give up"
        ),
        "Working together can help solve a problem" => matches!(
            answer.as_str(),
            "teamwork"
                | "cooperation"
                | "working together can solve problems"
                | "people can accomplish more together"
        ),
        _ => false,
    }
}

/// Read the explicit shared property of a simile, without projecting
/// unrelated traits from the comparison object onto the subject.
pub fn comparison(lex: &Lexicon, lines: &[String], q: &str) -> Option<Answer> {
    let tail = q
        .strip_prefix("why does the author compare ")
        .or_else(|| q.strip_prefix("why did the author compare "))?;
    let (subject, object) = tail.split_once(" to ")?;
    if subject.is_empty() || object.is_empty() {
        return None;
    }
    let mut found = None;
    for (id, s) in lines.iter().enumerate() {
        let line = s.trim_end_matches(['.', '!']).to_lowercase();
        let Some(rest) = line.strip_prefix(subject) else {
            continue;
        };
        let Some(rest) = rest
            .strip_prefix(" was as ")
            .or_else(|| rest.strip_prefix(" is as "))
        else {
            continue;
        };
        let Some((quality, reference)) = rest.split_once(" as ") else {
            continue;
        };
        if reference != object
            || !quality.chars().all(char::is_alphabetic)
            || !lex.has_type(quality, &lexicon_grammaticae::WordType::Adjective)
        {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(Answer {
            text: format!("To emphasize how {quality} {subject} is"),
            ids: vec![id],
            reason: format!(
                "The comparison gives both things the quality “{quality}”. Sentence {} says “{s}”",
                id + 1
            ),
        });
    }
    found
}
