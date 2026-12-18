//! Rust dialogue rules for small, explicitly taught noun descriptions.
pub mod extract;
use lexicon_memoria::lessons::{
    Field::{self, *},
    Lesson, Notebook, Update, phrase,
};

#[derive(Default, Clone, Debug)]
pub struct Session {
    focus: Option<String>,
    last: Option<Field>,
    inference: Option<Field>,
}

fn bare(s: &str) -> &str {
    ["a ", "an ", "the "]
        .iter()
        .find_map(|a| s.strip_prefix(a))
        .unwrap_or(s)
}
fn article(s: &str) -> &str {
    if s.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}
fn subject<'a>(book: &'a Notebook, s: &str, focus: Option<&'a str>) -> Option<&'a str> {
    let s = bare(s);
    if matches!(s, "it" | "they" | "that") {
        return focus;
    }
    book.names()
        .find(|&n| n == s || s.strip_suffix('s') == Some(n))
}
fn text(l: &Lesson, f: Field) -> String {
    match l.current(f) {
        Some(c) if c.tentative => format!("possibly {}", c.value),
        Some(c) => c.value.clone(),
        None => "unknown".into(),
    }
}
fn summary(n: &str, l: &Lesson) -> String {
    let d = text(l, Definition);
    let mut out = format!("You described {} {n} as {} {d}.", article(n), article(&d));
    for (f, verb) in [
        (Diet, "eats"),
        (Habitat, "lives in"),
        (Purpose, "is used for"),
    ] {
        if let Some(c) = l.current(f) {
            out.push_str(&format!(
                " It {}{verb} {}.",
                if c.tentative { "possibly " } else { "" },
                c.value
            ));
        }
    }
    out
}
fn missing(l: &Lesson) -> Option<Field> {
    let kind = l.current(Definition)?.value.split_whitespace().last()?;
    let fields: &[Field] = match kind {
        "tool" | "instrument" | "vehicle" => &[Purpose],
        "plant" | "tree" => &[Habitat],
        "animal" | "creature" | "bird" | "fish" | "mammal" | "insect" => &[Diet, Habitat],
        _ => return None,
    };
    fields.iter().copied().find(|&f| l.current(f).is_none())
}

fn prompt(n: &str, l: &Lesson) -> String {
    match missing(l) {
        Some(Purpose) => format!(" What is {} {n} used for?", article(n)),
        Some(Habitat) => " Where does it live?".into(),
        Some(Diet) => format!(" What does {} {n} eat?", article(n)),
        _ => String::new(),
    }
}

/// A suggestion needs two independent lesson names and no contrary
/// examples. A tentative example alone never supplies a vote.
fn infer(book: &Notebook, noun: &str, field: Field) -> (String, String) {
    let groups = book.evidence(noun, field);
    let action = match field {
        Diet => "eat",
        Habitat => "live in",
        Purpose => "be used for",
        Definition => unreachable!(),
    };
    let details = groups
        .iter()
        .take(4)
        .map(|(value, group)| {
            let names = group
                .confirmed
                .iter()
                .take(3)
                .copied()
                .collect::<Vec<_>>()
                .join(", ");
            let possible = group.tentative.len();
            let mut parts = Vec::new();
            if !names.is_empty() {
                parts.push(names);
            }
            if possible > 0 {
                parts.push(format!("{possible} uncertain"));
            }
            format!("{value} ({})", parts.join(", "))
        })
        .collect::<Vec<_>>()
        .join(", ");
    let reason = if groups.is_empty() {
        "I found no other lessons with the same description and that detail.".into()
    } else {
        format!("Examples with the same description include {details}.")
    };
    let answer = if groups.len() > 1 {
        format!("The examples disagree. {reason}")
    } else if let Some((value, group)) = groups
        .first_key_value()
        .filter(|(_, g)| g.confirmed.len() >= 2)
    {
        format!(
            "Based on {} and {}, {article} {noun} might {action} {value}. That's a guess.",
            group.confirmed[0],
            group.confirmed[1],
            article = article(noun)
        )
    } else {
        "I need at least two matching, confirmed examples to make a guess.".into()
    };
    (answer, reason)
}

impl Session {
    /// Wording can vary, but the claims and uncertainty come from the notebook.
    pub fn describe(&mut self, book: &Notebook, raw: &str, join: bool) -> Option<String> {
        let q = raw
            .trim()
            .trim_end_matches(['?', '.', '!'])
            .to_ascii_lowercase();
        let restate = matches!(q.as_str(), "say that another way" | "rephrase that");
        let target = if restate && self.last == Some(Definition) {
            "it"
        } else {
            q.strip_prefix("tell me about ")
                .or_else(|| q.strip_prefix("describe "))?
        };
        let n = subject(book, target, self.focus.as_deref())?.to_string();
        let lesson = book.get(&n)?;
        let mut reply = if restate {
            let mut details = Vec::new();
            for (field, label) in [(Diet, "diet"), (Habitat, "habitat"), (Purpose, "purpose")] {
                if lesson.current(field).is_some() {
                    details.push(format!("{label} is {}", text(lesson, field)));
                }
            }
            let d = text(lesson, Definition);
            let mut line = format!("In your lesson, the {n} is {} {d}.", article(&d));
            for detail in details {
                line.push_str(&format!(" Its {detail}."));
            }
            line
        } else {
            summary(&n, lesson)
        };
        if join {
            reply = reply
                .replacen(". It ", ", and it ", 1)
                .replacen(". Its ", ", and its ", 1);
        }
        self.focus = Some(n);
        self.last = Some(Definition);
        self.inference = None;
        Some(reply)
    }

    /// Reconstruct the next question without consuming a pending lesson.
    pub fn pending_prompt(&self, book: &Notebook) -> Option<String> {
        let noun = self.focus.as_deref()?;
        let next = prompt(noun, book.get(noun)?);
        (!next.is_empty()).then(|| format!("About {noun} — {}", next.trim()))
    }

    /// Unrelated turns release pronoun focus. Explicit resumption restores it.
    pub fn respond(
        &mut self,
        book: &mut Notebook,
        raw: &str,
        unfamiliar: impl Fn(&str) -> bool,
    ) -> Option<String> {
        self.respond_inner(book, raw, &unfamiliar)
    }
    fn respond_inner(
        &mut self,
        book: &mut Notebook,
        raw: &str,
        unfamiliar: &dyn Fn(&str) -> bool,
    ) -> Option<String> {
        if raw.trim().to_ascii_lowercase().starts_with("learn this: ") {
            let reject = || "I couldn't verify the whole lesson. Nothing was changed.".to_owned();
            let body = raw.trim()[12..].trim_end_matches('.');
            if body.len() > 512 || body.contains(['?', '!', '\n']) {
                return Some(reject());
            }
            // Expand only supported shared-subject predicates. Never
            // split lists of foods or infer a second subject.
            let mut expanded = body.to_ascii_lowercase();
            // A relative can modify the defined noun only in the first
            // sentence. Never turn a relative about food into a habitat.
            let first = expanded.split(". ").next()?;
            if let Some((_, predicate)) = first.split_once(" that ") {
                if !["eats ", "lives in ", "is used for "]
                    .iter()
                    .any(|p| predicate.starts_with(p))
                {
                    return Some(reject());
                }
                expanded = expanded.replacen(" that ", ". it ", 1);
            }
            expanded = expanded
                .replace(" and eats ", ". it eats ")
                .replace(" and lives in ", ". it lives in ")
                .replace(" and is used for ", ". it is used for ");
            let clauses = expanded.split(". ").collect::<Vec<_>>();
            if !(2..=4).contains(&clauses.len()) {
                return Some(reject());
            }
            let mut seen = Vec::new();
            let mut draft = book.clone();
            let mut session = Session::default();
            for (i, clause) in clauses.iter().enumerate() {
                let lower = clause.to_ascii_lowercase();
                let field = if i == 0
                    && (lower.starts_with("a ") || lower.starts_with("an "))
                    && lower.contains(" is a")
                {
                    Definition
                } else if i > 0 && lower.starts_with("it eats ") {
                    Diet
                } else if i > 0 && lower.starts_with("it lives in ") {
                    Habitat
                } else if i > 0 && lower.starts_with("it is used for ") {
                    Purpose
                } else {
                    return Some(reject());
                };
                if seen.contains(&field)
                    || clause.contains(" that ")
                    || clause.contains(" and it ")
                    || clause.contains(" and then ")
                {
                    return Some(reject());
                }
                seen.push(field);
                let _ = session.respond_inner(&mut draft, clause, unfamiliar);
                let Some(n) = session.focus.as_deref() else {
                    return Some(reject());
                };
                let Some(claim) = draft.get(n).and_then(|l| l.current(field)) else {
                    return Some(reject());
                };
                if session.last != Some(field)
                    || !lower.ends_with(&format!(" {}", claim.value))
                    || claim.tentative
                {
                    return Some(reject());
                }
                let requested = match field {
                    Definition => lower.split_once(" is ").map(|(_, v)| bare(v)),
                    Diet => lower.strip_prefix("it eats "),
                    Habitat => lower.strip_prefix("it lives in "),
                    Purpose => lower.strip_prefix("it is used for "),
                };
                if requested != Some(claim.value.as_str()) {
                    return Some(reject());
                }
            }
            let n = session.focus.as_deref()?;
            let reply = summary(n, draft.get(n)?);
            *book = draft;
            *self = session;
            return Some(reply);
        }
        let previous = self.focus.take().filter(|n| book.get(n).is_some());
        let last = self.last.take();
        let inferred = self.inference.take();
        let raw = raw.trim();
        if raw.len() > 256 || raw.chars().any(char::is_control) {
            return None;
        }
        let normalized = raw.trim_end_matches(['.', '?', '!']).to_ascii_lowercase();
        let q = normalized.as_str();
        let resolve = |s: &str| subject(book, s, previous.as_deref()).map(str::to_owned);
        if matches!(q, "why" | "how do you know" | "which examples") {
            if let (Some(field), Some(n)) = (inferred, previous.as_deref()) {
                let reason = infer(book, n, field).1;
                self.focus = previous;
                self.inference = Some(field);
                return Some(reason);
            }
        }
        if matches!(q, "list fictional lessons" | "list other lessons") {
            let fictional = q == "list fictional lessons";
            let names = book.by_fiction(fictional).collect::<Vec<_>>();
            self.focus = previous;
            let label = if fictional {
                "Fictional lessons"
            } else {
                "Other user-taught lessons"
            };
            let items = if names.is_empty() {
                "none".into()
            } else {
                names.join(", ")
            };
            return Some(format!(
                "{label} with confirmed descriptions include {items}."
            ));
        }
        if let Some(name) = q.strip_prefix("where did you learn about ") {
            let n = resolve(name)?;
            let lesson = book.get(&n)?;
            let definition = lesson.current(Definition)?;
            let scope = if lesson.fictional() {
                "a fictional lesson"
            } else {
                "a personal lesson"
            };
            let certainty = if definition.tentative {
                " Tentative."
            } else {
                ""
            };
            self.focus = Some(n);
            return Some(format!(
                "You taught me this as {scope}.{certainty} You said “{}”",
                definition.source
            ));
        }
        for (prefix, field, action) in [
            ("what is the diet pattern for ", Diet, "eat"),
            ("what is the habitat pattern for ", Habitat, "live in"),
            ("what is the purpose pattern for ", Purpose, "are used for"),
        ] {
            if let Some(name) = q.strip_prefix(prefix) {
                let n = resolve(name)?;
                let lesson = book.get(&n)?;
                let mut groups = book.evidence(&n, field);
                if let Some(c) = lesson.current(field).filter(|c| !c.tentative) {
                    groups.entry(&c.value).or_default().confirmed.push(&n);
                }
                let total: usize = groups.values().map(|g| g.confirmed.len()).sum();
                let majority = groups
                    .iter()
                    .find(|(_, g)| g.confirmed.len() >= 2 && g.confirmed.len() * 2 > total);
                let Some((value, group)) = majority else {
                    return Some("There is no clear pattern among confirmed examples.".into());
                };
                let mut reply = format!(
                    "{} of {total} confirmed examples with that description {action} {value}.",
                    group.confirmed.len()
                );
                for (other, examples) in &groups {
                    if other != value && !examples.confirmed.is_empty() {
                        reply.push_str(&format!(
                            " Exceptions for {other} include {}.",
                            examples.confirmed.join(", ")
                        ));
                    }
                }
                self.focus = Some(n);
                return Some(reply);
            }
        }
        if let Some(name) = q.strip_prefix("which lessons are similar to ") {
            let n = resolve(name)?;
            let related = book.related(&n);
            let response = if related.is_empty() {
                "No other lessons have the same description.".to_owned()
            } else {
                format!(
                    "The closest lessons about things with the same description are {}.",
                    related.into_iter().take(5).collect::<Vec<_>>().join(", ")
                )
            };
            self.focus = Some(n);
            return Some(response);
        }
        for (prefix, suffix, field) in [
            ("what might ", " eat", Diet),
            ("where might ", " live", Habitat),
            ("what might ", " be used for", Purpose),
        ] {
            if let Some(name) = q.strip_prefix(prefix).and_then(|s| s.strip_suffix(suffix)) {
                let n = resolve(name)?;
                let lesson = book.get(&n)?;
                self.focus = Some(n.clone());
                if lesson.current(field).is_some() {
                    self.last = Some(field);
                    return Some(summary(&n, lesson));
                }
                self.inference = Some(field);
                return Some(infer(book, &n, field).0);
            }
        }
        for (prefix, field) in [
            ("which of my lessons mention eating ", Diet),
            ("which ones eat ", Diet),
            ("which ones live in ", Habitat),
            ("which ones are used for ", Purpose),
        ] {
            if let Some(value) = q.strip_prefix(prefix).filter(|v| phrase(v)) {
                if book.names().next().is_none() {
                    return None;
                }
                let names: Vec<_> = book
                    .matching(field, value)
                    .map(|(name, tentative)| {
                        if tentative {
                            format!("{name} (uncertain)")
                        } else {
                            name.to_owned()
                        }
                    })
                    .collect();
                return Some(if names.is_empty() {
                    "I found no exact match in your current lessons.".into()
                } else {
                    format!("Your current lessons match {}.", names.join(", "))
                });
            }
        }
        // Compare current claims on demand so corrections and forgetting take effect immediately.
        if let Some(pair) = q.strip_prefix("compare ") {
            let (a, b) = pair
                .split_once(" and ")
                .or_else(|| pair.split_once(" with "))?;
            let (a, b) = (resolve(a)?, resolve(b)?);
            let (left, right) = (book.get(&a)?, book.get(&b)?);
            let mut lines = vec![format!("From your lessons about {a} and {b}.")];
            for (field, label) in [
                (Definition, "Description"),
                (Diet, "Diet"),
                (Habitat, "Habitat"),
                (Purpose, "Purpose"),
            ] {
                if left.current(field).is_none() && right.current(field).is_none() {
                    continue;
                }
                let (x, y) = (text(left, field), text(right, field));
                if x == y {
                    lines.push(format!("{label} for both — {x}."));
                } else {
                    lines.push(format!("{label} — {x} for {a}, {y} for {b}."));
                }
            }
            return Some(lines.join(" "));
        }
        if q == "list unfinished lessons" {
            let mut open = book
                .names()
                .filter_map(|name| {
                    let l = book.get(name)?;
                    let question = prompt(name, l);
                    if question.is_empty() {
                        return None;
                    }
                    let updated = [Definition, Diet, Habitat, Purpose]
                        .into_iter()
                        .filter_map(|field| l.current(field).map(|c| c.learned_at))
                        .max()?;
                    Some((std::cmp::Reverse(updated), name))
                })
                .collect::<Vec<_>>();
            open.sort_unstable();
            self.focus = previous;
            return Some(if open.is_empty() {
                "There are no unfinished lessons.".into()
            } else {
                format!(
                    "Unfinished lessons include {}.",
                    open.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")
                )
            });
        }
        if let Some(name) = q
            .strip_prefix("resume lesson about ")
            .or_else(|| q.strip_prefix("continue teaching you about "))
        {
            let Some(n) = resolve(name) else {
                return Some("I couldn't find that lesson.".into());
            };
            let l = book.get(&n)?;
            self.focus = Some(n.clone());
            return Some(summary(&n, l) + &prompt(&n, l));
        }
        if q == "what else do you need to know" || q == "what is missing" {
            let n = previous?;
            let l = book.get(&n)?;
            let question = prompt(&n, l);
            self.focus = Some(n.clone());
            let Some(field) = missing(l) else {
                return Some(format!("I have the usual details for {n}."));
            };
            let evidence = book.evidence(&n, field);
            let mut response = format!("About {n} —{}", question);
            if evidence.len() == 1 && evidence.values().next()?.confirmed.len() >= 2 {
                response.push(' ');
                response.push_str(&infer(book, &n, field).0);
                self.inference = Some(field);
            } else if evidence.len() > 1 {
                response.push_str(" The other examples disagree, so I need your answer.");
            }
            return Some(response);
        }
        if q == "resume lesson" || q == "resume the lesson" {
            let n = book.recent()?;
            self.focus = Some(n.into());
            let l = book.get(n)?;
            return Some(summary(n, l) + &prompt(n, l));
        }
        if matches!(
            q,
            "why" | "how do you know" | "who told you" | "what changed"
        ) {
            let n = previous?;
            let f = last?;
            let l = book.get(&n)?;
            let claim = l.current(f)?;
            self.focus = Some(n);
            self.last = Some(f);
            if q == "what changed" {
                return Some(format!(
                    "The history runs from oldest to newest. {}.",
                    l.history(f)
                        .iter()
                        .map(|c| c.value.as_str())
                        .collect::<Vec<_>>()
                        .join(" → ")
                ));
            }
            return Some(format!("You told me “{}”", claim.source));
        }
        for (prefix, f) in [
            ("forget the purpose of ", Purpose),
            ("forget the diet of ", Diet),
            ("forget the habitat of ", Habitat),
            ("forget the lesson about ", Definition),
        ] {
            if let Some(s) = q.strip_prefix(prefix).filter(|_| !raw.contains('?')) {
                let n = resolve(s)?;
                let removed = book.forget(&n, f);
                return Some(if removed {
                    format!("I forgot that lesson information about {n}, including its history.")
                } else {
                    "I didn't have that information.".into()
                });
            }
        }
        for (prefix, suffix, f) in [
            ("what can i use ", " for", Purpose),
            ("what is the diet of ", "", Diet),
            ("what is the habitat of ", "", Habitat),
            ("what is ", " used for", Purpose),
            ("what does ", " eat", Diet),
            ("where does ", " live", Habitat),
            ("what have you learned about ", "", Definition),
            ("what do you know about ", "", Definition),
            ("what is ", "", Definition),
            ("define ", "", Definition),
            ("propose prolog for ", "", Definition),
        ] {
            if let Some(s) = q.strip_prefix(prefix).and_then(|s| s.strip_suffix(suffix)) {
                let n = resolve(s)?;
                let l = book.get(&n)?;
                self.focus = Some(n.clone());
                if prefix == "propose prolog for " {
                    let kind = l.current(Definition)?.value.split_whitespace().last()?;
                    let mut out = format!("% Review only. User lesson.\nnoun_kind({n}, {kind}).");
                    if l.fictional() {
                        out.push_str(&format!("\nfictional({n})."));
                    }
                    for (field, predicate) in
                        [(Diet, "eats"), (Habitat, "habitat"), (Purpose, "used_for")]
                    {
                        if let Some(c) = l.current(field).filter(|c| !c.tentative) {
                            out.push_str(&format!(
                                "\n{predicate}({n}, {}).",
                                c.value.replace(' ', "_")
                            ));
                        }
                    }
                    return Some(out);
                }
                if l.current(f).is_none() {
                    return Some("You haven't told me yet.".into());
                }
                self.last = Some(f);
                return Some(match f {
                    Definition => summary(&n, l),
                    Purpose => format!("You said it is used for {}.", text(l, f)),
                    Diet => format!("You said it eats {}.", text(l, f)),
                    Habitat => format!("You said it lives in {}.", text(l, f)),
                });
            }
        }
        if let Some(body) = q.strip_prefix("does ") {
            for (link, f) in [(" eat ", Diet), (" live in ", Habitat)] {
                if let Some((name, value)) = body.split_once(link) {
                    let n = resolve(name)?;
                    let lesson = book.get(&n)?;
                    self.focus = Some(n.clone());
                    if let Some(c) = lesson.current(f).filter(|c| c.value == value) {
                        self.last = Some(f);
                        return Some(if c.tentative {
                            "You suggested that, but you weren't sure.".into()
                        } else {
                            format!("Yes, according to your lesson about {n}.")
                        });
                    }
                    return Some("Your lesson doesn't establish that.".into());
                }
            }
        }
        if let Some((name, kind)) = q.strip_prefix("is ").and_then(|s| {
            bare(s)
                .split_once(" a ")
                .or_else(|| bare(s).split_once(" an "))
        }) {
            let n = resolve(name)?;
            let l = book.get(&n)?;
            let description = text(l, Definition);
            self.focus = Some(n.clone());
            self.last = Some(Definition);
            return Some(
                if description == kind || description.ends_with(&format!(" {kind}")) {
                    format!("Yes, according to your description. {}", summary(&n, l))
                } else {
                    "Your lesson doesn't establish that.".into()
                },
            );
        }
        if raw.contains('?') || q.contains('.') {
            return None;
        }
        let correction = q
            .strip_prefix("actually, ")
            .or_else(|| q.strip_prefix("correction: "));
        let statement = correction.unwrap_or(q);
        let tentative = statement.strip_prefix("i think ");
        let statement = tentative.unwrap_or(statement);
        for (link, f) in [
            (" is a ", Definition),
            (" is an ", Definition),
            (" is used for ", Purpose),
            (" eats ", Diet),
            (" lives in ", Habitat),
        ] {
            let Some((subject, value)) = statement.split_once(link) else {
                continue;
            };
            if !phrase(value)
                || value.split_whitespace().count() > 6
                || value.split_whitespace().any(|w| {
                    matches!(
                        w,
                        "if" | "not"
                            | "never"
                            | "but"
                            | "because"
                            | "or"
                            | "maybe"
                            | "might"
                            | "is"
                            | "was"
                            | "that"
                    )
                })
            {
                return None;
            }
            let n = if f == Definition {
                let noun = subject
                    .strip_prefix("a ")
                    .or_else(|| subject.strip_prefix("an "))?;
                if !phrase(noun) || noun.contains(' ') || noun.len() > 40 || tentative.is_some() {
                    return None;
                }
                if book.get(noun).is_none()
                    && ((!value.split_whitespace().any(|w| w == "fictional") && !unfamiliar(noun))
                        || !matches!(
                            value.split_whitespace().last()?,
                            "animal"
                                | "creature"
                                | "bird"
                                | "plant"
                                | "tree"
                                | "fish"
                                | "mammal"
                                | "insect"
                                | "tool"
                                | "instrument"
                                | "vehicle"
                        ))
                {
                    return None;
                }
                noun.to_owned()
            } else {
                resolve(subject)?
            };
            let outcome = book.teach(&n, f, value, raw, tentative.is_some(), correction.is_some());
            let Some(l) = book.get(&n) else {
                return Some(
                    "I couldn't store that lesson. Check its length or forget an unused lesson."
                        .into(),
                );
            };
            self.focus = Some(n.clone());
            self.last = Some(f);
            return Some(match outcome {
                Update::Rejected => "I couldn't save that lesson.".into(),
                Update::Conflict => format!(
                    "I have “{}” for {n}. To replace it, say “Actually, {statement}.”",
                    text(l, f)
                ),
                Update::Duplicate => format!("I already have that for {n}.{}", prompt(&n, l)),
                Update::Stored => format!("I'll remember that about {n}.{}", prompt(&n, l)),
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfamiliar_nouns_and_pronoun_boundaries() {
        let mut book = Notebook::default();
        let mut session = Session::default();
        assert!(
            session
                .respond(&mut book, "A cat is an animal.", |_| false)
                .is_none()
        );
        assert!(
            session
                .respond(&mut book, "A nimblet is an animal.", |_| true)
                .unwrap()
                .contains("eat")
        );
        assert!(
            session
                .respond(&mut book, "It eats grass?", |_| true)
                .is_none()
        );
        assert!(
            session
                .respond(&mut book, "It eats oats.", |_| true)
                .is_none()
        );
        assert!(book.get("nimblet").unwrap().current(Diet).is_none());
        assert!(
            session
                .respond(&mut book, "A nimblet eats grass.", |_| true)
                .is_some()
        );
        assert_eq!(
            book.get("nimblet").unwrap().current(Diet).unwrap().value,
            "grass"
        );
    }

    #[test]
    fn proposals_cannot_include_raw_prolog() {
        let mut book = Notebook::default();
        let mut session = Session::default();
        session
            .respond(&mut book, "A glim is a fictional creature.", |_| true)
            .unwrap();
        assert!(
            session
                .respond(&mut book, "It eats food). injected(x).", |_| true)
                .is_none()
        );
        let draft = session
            .respond(&mut book, "Propose Prolog for glim.", |_| true)
            .unwrap();
        assert!(draft.contains("fictional(glim)."));
        assert!(!draft.contains("injected"));
    }
}

#[test]
fn coordinated_lessons_are_atomic_and_paraphrases_keep_uncertainty() {
    let mut session = Session::default();
    let mut book = Notebook::default();
    let bad = "Learn this: A flibbit is a fictional animal. It eats fish that lives in ponds.";
    assert!(
        session
            .respond(&mut book, bad, |_| true)
            .unwrap()
            .contains("Nothing was changed")
    );
    assert!(book.get("flibbit").is_none());
    session
        .respond(
            &mut book,
            "Learn this: A flibbit is a fictional animal that eats seeds and berries.",
            |_| true,
        )
        .unwrap();
    session
        .respond(&mut book, "I think it lives in ponds.", |_| true)
        .unwrap();
    for join in [false, true] {
        let desc = session
            .describe(&book, "Describe the flibbit.", join)
            .unwrap();
        let alt = session.describe(&book, "Rephrase that.", join).unwrap();
        assert_ne!(desc, alt);
        for line in [desc, alt] {
            assert!(
                line.contains("possibly")
                    && line.contains("seeds and berries")
                    && line.contains("ponds"),
                "{line}"
            );
        }
    }
}
