//! Translate a small conditional exercise into Logos literals. Never store
//! assumptions in the user's profile.
use lexicon_grammaticae::rephrase::{alternatives, conditional, state_phrase};
use lexicon_logos::conditions::{Literal, Rules};
#[derive(Clone, Debug, Default)]
pub(super) struct Exercise {
    rules: Rules,
    sources: Vec<String>,
    last_query: Option<String>,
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
                "and"
                    | "or"
                    | "if"
                    | "unless"
                    | "not"
                    | "maybe"
                    | "probably"
                    | "is"
                    | "because"
                    | "only"
            )
        })
    {
        return None;
    }
    let property = state_phrase(property);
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
        if let Some((left, right, exclusive)) = alternatives(&s) {
            let (a, b) = (literal(left)?, literal(&right)?);
            if a.key == b.key {
                return None;
            }
            let implications = lexicon_logos::conditions::alternatives(a, b, exclusive);
            if self.sources.len() + implications.len() > 32 {
                return None;
            }
            for (need, result) in implications {
                self.rules.add(vec![need], result, self.sources.len());
                self.sources
                    .push(format!("{}.", raw.trim().trim_end_matches(['.', '!'])));
            }
            return Some(());
        }
        let (needs, out) = if let Some((parts, right)) = conditional(&s) {
            let needs = parts
                .iter()
                .map(|s| literal(s))
                .collect::<Option<Vec<_>>>()?;
            (needs, literal(right)?)
        } else if let Some((effect, cause)) = s.split_once(" because ") {
            // An explicit reason supplies both an observation and the local
            // causal link. Never turn a mere implication into a cause.
            let result = literal(effect)?;
            let premise = literal(cause)?;
            if !self.rules.mentions(&result.key)
                || self.sources.len() >= 31
                || result.key == premise.key
            {
                return None;
            }
            self.rules
                .add(Vec::new(), premise.clone(), self.sources.len());
            self.sources.push(format!("{}.", super::events::cap(cause)));
            (vec![premise], result)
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
        if e.support.is_some() != e.opposition.is_some() {
            let path = e.support.as_ref().or(e.opposition.as_ref())?;
            if let Some(input) = self.rules.disputed_input(path) {
                let conflict = self.rules.prove(&input);
                let reason = conflict
                    .support
                    .into_iter()
                    .chain(conflict.opposition)
                    .flatten()
                    .map(|i| self.sources[i].as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                return Some((
                    format!(
                        "The premises conflict about whether {}. I can't rely on that chain.",
                        input.key
                    ),
                    reason,
                ));
            }
        }
        let verdict = match (&e.support, &e.opposition) {
            (Some(_), Some(_)) => "The statements conflict.",
            (Some(_), None) => "Yes —",
            (None, Some(_)) => "No —",
            _ => {
                let gaps = self.rules.missing(&goal);
                if !gaps.is_empty() {
                    let missing = gaps
                        .iter()
                        .map(|gap| {
                            if gap.positive {
                                gap.key.clone()
                            } else {
                                gap.key.replacen(" is ", " is not ", 1)
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" and ");
                    let reason = format!("One possible chain still needs evidence that {missing}.");
                    return Some((
                        format!("There is not enough information to decide. {reason}"),
                        reason,
                    ));
                }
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

    fn revise(&mut self, text: &str) -> Option<()> {
        if text.len() > 300 || self.sources.len() >= 32 {
            return None;
        }
        let fact = literal(text)?;
        if !self.rules.mentions(&fact.key) {
            return None;
        }
        self.rules.replace_fact(fact, self.sources.len());
        self.sources.push(format!("{text}."));
        Some(())
    }

    pub fn respond(&mut self, raw: &str) -> Option<(String, String)> {
        let mut q = super::normalize(raw);
        if !self.sources.is_empty() {
            if let Some(clause) = super::after(
                &q,
                &[
                    "can we conclude that ",
                    "can i conclude that ",
                    "does it follow that ",
                    "does that mean ",
                    "can we infer that ",
                ],
            ) {
                let (name, property) = clause.split_once(" is ")?;
                q = format!("is {name} {property}");
            }
        }
        if !self.sources.is_empty() && q.starts_with("why is ") {
            let query = q.strip_prefix("why ")?;
            let reply = self.answer(query)?;
            self.last_query = Some(query.to_owned());
            return Some(reply);
        }
        if !self.sources.is_empty() && q.starts_with("is ") {
            let reply = self.answer(&q)?;
            self.last_query = Some(q);
            return Some(reply);
        }
        if !self.sources.is_empty() {
            // Evaluate explicit paired assumptions without changing the exercise.
            if let Some((premises, goal)) =
                q.strip_prefix("if ").and_then(|s| s.split_once(", would "))
            {
                let (subject, predicate) = goal.split_once(" be ")?;
                let mut branch = self.clone();
                let mut keys = Vec::new();
                for premise in premises.split(" and ") {
                    let key = literal(premise)?.key;
                    if keys.contains(&key) || keys.len() == 2 {
                        return Some((
                            "Please give one or two distinct assumptions.".into(),
                            "Each premise needs a single value.".into(),
                        ));
                    }
                    keys.push(key);
                    branch.revise(premise)?;
                }
                let (answer, proof) = branch.answer(&format!("is {subject} {predicate}"))?;
                return Some((
                    format!("{answer} (Assuming {premises}.)"),
                    format!("Assuming {premises}. {proof}"),
                ));
            }
            if let Some(assumption) = q.strip_prefix("what if ") {
                let query = self.last_query.as_deref()?;
                let mut branch = self.clone();
                branch.revise(assumption)?;
                let (answer, proof) = branch.answer(query)?;
                return Some((
                    format!("{answer} (Assuming {assumption}.)"),
                    format!("Assuming {assumption}. {proof}"),
                ));
            }
            if !raw.contains('?') {
                if let Some(fact) =
                    super::after(&q, &["actually, ", "correction, ", "correction: "])
                {
                    self.revise(fact)?;
                    return Some((
                        format!("I've corrected the premise to “{fact}”."),
                        self.sources.last()?.clone(),
                    ));
                }
            }
        }
        if self.sources.is_empty() && conditional(&q).is_none() && !q.starts_with("either ") {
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
