//! Translate a small conditional exercise into Logos literals. Never store
//! assumptions in the user's profile.
use lexicon_logos::conditions::{Literal, Rules};
#[derive(Clone, Debug, Default)]
pub(super) struct Exercise {
    rules: Rules,
    sources: Vec<String>,
}

fn literal(s: &str) -> Option<Literal> {
    let (subject, property) = s.split_once(" is ")?;
    let subject = subject.strip_prefix("the ").unwrap_or(subject);
    let positive = !property.starts_with("not ");
    let property = property.strip_prefix("not ").unwrap_or(property);
    if subject.is_empty()
        || !subject.chars().all(char::is_alphabetic)
        || property.is_empty()
        || property.split_whitespace().count() > 4
        || !property.chars().all(|c| c.is_alphabetic() || c == ' ')
        || property.split_whitespace().any(|w| {
            matches!(
                w,
                "and" | "or" | "if" | "unless" | "not" | "maybe" | "probably" | "is"
            )
        })
    {
        return None;
    }
    Some(Literal {
        key: format!("{subject} is {property}"),
        positive,
    })
}

impl Exercise {
    fn read(&mut self, raw: &str) -> Option<()> {
        if raw.len() > 300 || self.sources.len() >= 32 || raw.contains('?') {
            return None;
        }
        let s = super::normalize(raw);
        let (needs, out) = if let Some(rule) = s.strip_prefix("if ") {
            let (left, right) = rule
                .split_once(", then ")
                .or_else(|| rule.split_once(" then "))
                .or_else(|| rule.split_once(", "))?;
            let needs = left
                .split(" and ")
                .map(literal)
                .collect::<Option<Vec<_>>>()?;
            (needs, literal(right)?)
        } else {
            let fact = literal(&s)?;
            if !self.rules.mentions(&fact.key) {
                return None;
            }
            (vec![], fact)
        };
        self.rules.add(needs, out, self.sources.len());
        self.sources
            .push(format!("{}.", raw.trim().trim_end_matches(['.', '!'])));
        Some(())
    }

    fn answer(&self, q: &str) -> Option<(String, String)> {
        let body = q.strip_prefix("is ")?;
        let (subject, predicate) = body.strip_prefix("the ").unwrap_or(body).split_once(' ')?;
        let goal = literal(&format!("{subject} is {predicate}"))?;
        if !self.rules.mentions(&goal.key) {
            return None;
        }
        let e = self.rules.prove(&goal);
        let verdict = match (&e.support, &e.opposition) {
            (Some(_), Some(_)) => "The statements conflict.",
            (Some(_), None) => "Yes —",
            (None, Some(_)) => "No —",
            _ => {
                return Some((
                    "There is not enough information to decide.".into(),
                    "No complete chain of stated conditions settles that question.".into(),
                ));
            }
        };
        let mut proof = Vec::new();
        for i in e.support.into_iter().chain(e.opposition).flatten() {
            let text = self.sources[i].as_str();
            if !proof.contains(&text) {
                proof.push(text);
            }
        }
        let why = proof.join(" ");
        Some((format!("{verdict} {why}"), why))
    }

    pub fn respond(&mut self, raw: &str) -> Option<(String, String)> {
        let q = super::normalize(raw);
        if !self.sources.is_empty() && q.starts_with("is ") {
            return self.answer(&q);
        }
        if !q.starts_with("if ") && self.sources.is_empty() {
            return None;
        }
        let mut next = self.clone();
        for clause in raw.split(". ") {
            next.read(clause)?;
        }
        let evidence = next.sources.last()?.clone();
        *self = next;
        Some(("I'll use that premise for this question.".into(), evidence))
    }
}
