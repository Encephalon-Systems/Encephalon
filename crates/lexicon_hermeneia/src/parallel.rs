//! Detect parallel actions in two explicitly cited, numbered paragraphs.
use super::context::Answer;
use lexicon_grammaticae::{Lexicon, WordType, roles::verb_lemma, utils::split_words};

struct Paragraph {
    words: Vec<String>,
    ids: Vec<usize>,
}

// A second text can restart its numbering. Never combine citations
// across a restart, even when only one paragraph occurs in each text.
fn sections(lines: &[String]) -> Vec<Vec<(u16, Paragraph)>> {
    let mut sections = vec![Vec::new()];
    let mut previous = 0;
    for (id, line) in lines.iter().enumerate() {
        for token in line.split_whitespace() {
            if let Ok(n) = token.trim_end_matches('.').parse::<u16>() {
                if n == 1 && previous != 0 {
                    sections.push(Vec::new());
                }
                previous = n;
                sections.last_mut().unwrap().push((
                    n,
                    Paragraph {
                        words: vec![],
                        ids: vec![],
                    },
                ));
            } else if let Some((_, p)) = sections.last_mut().unwrap().last_mut() {
                if p.ids.last() != Some(&id) {
                    p.ids.push(id);
                }
                p.words
                    .extend(split_words(token).into_iter().map(|s| s.to_lowercase()));
            }
        }
    }
    sections
}

fn actions(lex: &Lexicon, p: &Paragraph) -> Vec<(String, String)> {
    if p.words.iter().any(|w| {
        matches!(
            w.as_str(),
            "no" | "never" | "without" | "not" | "might" | "would" | "could" | "if"
        ) || w.ends_with("n't")
    }) {
        return vec![];
    }
    let mut actions = Vec::new();
    for (i, word) in p.words.iter().enumerate() {
        if i == 0
            || matches!(
                p.words[i - 1].as_str(),
                "a" | "an" | "the" | "this" | "their" | "his" | "her" | "our" | "my" | "its"
            )
        {
            continue;
        }
        if ![WordType::VerbPast, WordType::VerbSg, WordType::VerbBase]
            .iter()
            .any(|t| lex.has_type(word, t))
        {
            continue;
        }
        let verb = verb_lemma(lex, word, &WordType::VerbPast);
        if matches!(verb.as_str(), "be" | "do" | "have" | "can" | "will" | "may") {
            continue;
        }
        if let Some(next) = p.words[i + 1..].iter().find(|w| {
            !matches!(
                w.as_str(),
                "a" | "an" | "the" | "this" | "their" | "his" | "her"
            )
        }) {
            if next.len() > 2
                && !matches!(
                    next.as_str(),
                    "and" | "but" | "then" | "into" | "from" | "with"
                )
            {
                actions.push((verb, next.clone()));
            }
        }
    }
    actions
}

pub struct Parallel {
    pub answer: Answer,
    first: Vec<String>,
    second: Vec<String>,
}

impl Parallel {
    // Accept only a comparison of the two participants. Extra claims about
    // emotions, necessity or outcomes need evidence beyond repetition.
    pub fn supports(&self, option: &str) -> bool {
        let lower = option.trim_end_matches('.').to_lowercase();
        let body = [
            "to show that ",
            "to show how ",
            "to emphasize that ",
            "to explain how ",
            "to suggest that ",
        ]
        .iter()
        .find_map(|s| lower.strip_prefix(s))
        .unwrap_or(&lower);
        let body = body.trim_start_matches("the ");
        if matches!(
            body,
            "same actions are repeated"
                | "same process repeats"
                | "two paragraphs describe the same sequence of events"
        ) {
            return true;
        }
        let Some((subject, other)) = [
            " follow the same steps as ",
            " follows the same steps as ",
            " go through the same process as ",
            " goes through the same process as ",
            " repeat the actions of ",
            " repeats the actions of ",
            " do the same things as ",
            " does the same things as ",
        ]
        .iter()
        .find_map(|s| body.split_once(s)) else {
            return false;
        };
        let other = other.trim_start_matches("the ");
        if !self.second.iter().any(|w| w == subject) {
            return false;
        }
        // Names elsewhere in the paragraph may be bystanders or objects.
        if self.first.first().is_some_and(|w| w == other)
            && self.second.first().is_some_and(|w| w == subject)
            && subject != other
        {
            return true;
        }
        // A possessive family relationship can identify an unnamed first actor.
        let Some((possessive, relation)) = self
            .second
            .windows(2)
            .find(|pair| pair[1] == subject && matches!(pair[0].as_str(), "her" | "his"))
            .map(|pair| (pair[0].as_str(), pair[1].as_str()))
        else {
            return false;
        };
        self.first.first().is_some_and(|w| w == possessive)
            && matches!(
                (possessive, relation, other),
                ("her", "children", "mother")
                    | ("his", "children", "father")
                    | ("her", "grandchildren", "grandmother")
                    | ("his", "grandchildren", "grandfather")
            )
    }
}

pub fn detect(lex: &Lexicon, lines: &[String], q: &str) -> Option<Parallel> {
    if q.split_whitespace()
        .any(|w| matches!(w, "not" | "never" | "except" | "least"))
        || !(q.contains("author") || q.contains("writer"))
        || !(q.contains("repeat") || q.contains("repetition") || q.contains("similar language"))
        || !(q.contains("why ") || q.contains("reason") || q.contains("purpose"))
    {
        return None;
    }
    let (_, refs) = q.rsplit_once("paragraphs ")?;
    let (a, b) = refs.trim_end_matches('?').split_once(" and ")?;
    let (a, b) = (a.parse::<u16>().ok()?, b.parse::<u16>().ok()?);
    if a == 0 || a >= b {
        return None;
    }
    let mut matches = sections(lines).into_iter().filter_map(|section| {
        let mut items = section.into_iter().filter(|(n, _)| *n == a || *n == b);
        let (start, left) = items.next()?;
        let (end, right) = items.next()?;
        if start != a || end != b || items.next().is_some() {
            return None;
        }
        compare(lex, a, b, left, right)
    });
    let only = matches.next()?;
    matches.next().is_none().then_some(only)
}

fn compare(lex: &Lexicon, a: u16, b: u16, left: Paragraph, right: Paragraph) -> Option<Parallel> {
    if [&left, &right]
        .iter()
        .any(|p| !(3..=120).contains(&p.words.len()))
    {
        return None;
    }
    let x = actions(lex, &left);
    let y = actions(lex, &right);
    let first: Vec<_> = x.iter().filter(|v| y.contains(v)).collect();
    let second: Vec<_> = y.iter().filter(|v| x.contains(v)).collect();
    if first != second || first.len() < 2 || !first.iter().any(|v| v.0 != first[0].0) {
        return None;
    }
    let pairs = first
        .iter()
        .map(|(v, n)| format!("{v} {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut ids = left.ids;
    ids.extend(right.ids);
    ids.dedup();
    let reason = format!("Paragraphs {a} and {b} repeat these actions in order: {pairs}.");
    Some(Parallel {
        answer: Answer {
            text: "The author may be highlighting the same sequence of actions".into(),
            reason,
            ids,
        },
        first: left.words,
        second: right.words,
    })
}
