//! Passage-local word meanings. Definitions and observed uses have different
//! evidential weight. Keep the source sentence for each clue.
use super::super::text::clean_target;

#[derive(Clone, Debug)]
enum Clue {
    Definition { article: String, meaning: String },
    Use { actor: String, purpose: String },
}

#[derive(Clone, Debug)]
struct Entry {
    word: String,
    clue: Clue,
    source: String,
}

#[derive(Clone, Debug)]
pub(in crate::answer) struct Vocabulary {
    entries: Vec<Entry>,
    focus: Option<String>,
}

fn capitalized(s: &str) -> String {
    let mut chars = s.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

fn noun(s: &str) -> Option<(&str, &str)> {
    let (article, word) = s.split_once(' ')?;
    (matches!(article, "a" | "an" | "the")
        && !word.is_empty()
        && word.chars().all(char::is_alphabetic))
    .then_some((article, word))
}

fn definition(subject: &str, meaning: &str) -> Option<(String, Clue)> {
    let (article, word) = noun(subject)?;
    if !meaning.starts_with("a ") && !meaning.starts_with("an ") {
        return None;
    }
    Some((
        word.into(),
        Clue::Definition {
            article: article.into(),
            meaning: meaning.into(),
        },
    ))
}

fn extract(line: &str) -> Option<(String, Clue)> {
    let lower = line.to_lowercase();
    if let Some((subject, meaning)) = lower
        .split_once(" is ")
        .or_else(|| lower.split_once(" means "))
    {
        if let Some(d) = definition(subject, meaning) {
            return Some(d);
        }
    }
    // A noun phrase followed by a comma-delimited explanation.
    if let Some((prefix, rest)) = lower.split_once(", ") {
        let (meaning, tail) = rest.split_once(", ")?;
        // A list such as "a map, a compass, and a hat" is not a gloss.
        if tail.starts_with("and ")
            || tail.starts_with("or ")
            || tail.contains(", ")
            || noun(tail).is_some()
        {
            return None;
        }
        let mut words = prefix.rsplit(' ');
        let word = words.next()?;
        return definition(&format!("{} {word}", words.next()?), meaning);
    }
    let (actor, rest) = lower.split_once(" used ")?;
    if !actor.chars().all(char::is_alphabetic) || !line.starts_with(char::is_uppercase) {
        return None;
    }
    let (subject, purpose) = rest.split_once(" to ")?;
    let (_, word) = noun(subject)?;
    if purpose.is_empty() {
        return None;
    }
    Some((
        word.into(),
        Clue::Use {
            actor: actor.into(),
            purpose: purpose.into(),
        },
    ))
}

impl Vocabulary {
    pub(super) fn parse(raw: &str) -> Option<Self> {
        let mut entries = Vec::new();
        let mut previous: Option<String> = None;
        for line in raw.split_terminator('.').map(str::trim) {
            // Resolve "used it" only immediately after a definition.
            let expanded = match (previous.take(), line.split_once(" used it to ")) {
                (Some(word), Some((actor, goal))) => format!("{actor} used the {word} to {goal}"),
                _ => line.to_owned(),
            };
            if let Some((word, clue)) = extract(&expanded) {
                if matches!(clue, Clue::Definition { .. }) {
                    previous = Some(word.clone());
                }
                entries.push(Entry {
                    word,
                    clue,
                    source: format!("{line}."),
                });
            }
        }
        let first = entries.first()?;
        let focus = entries
            .iter()
            .all(|e| e.word == first.word)
            .then(|| first.word.clone());
        Some(Self { entries, focus })
    }

    pub(super) fn answer(&mut self, q: &str) -> Option<(String, String)> {
        let q = q
            .strip_suffix(" in this passage")
            .or_else(|| q.strip_suffix(" here"))
            .unwrap_or(q);
        if let Some(description) = q
            .strip_prefix("which word means ")
            .or_else(|| q.strip_prefix("what word means "))
        {
            let target = clean_target(description)?;
            let mut matches = self.entries.iter().filter(|entry| match &entry.clue {
                Clue::Definition { meaning, .. } => clean_target(meaning).as_ref() == Some(&target),
                _ => false,
            });
            let entry = matches.next()?;
            if matches.any(|e| e.word != entry.word) {
                self.focus = None;
                return Some((
                    "More than one word matches that description.".into(),
                    "The passage gives them the same definition.".into(),
                ));
            }
            self.focus = Some(entry.word.clone());
            return Some((
                format!("{}.", capitalized(&entry.word)),
                entry.source.clone(),
            ));
        }
        let (target, usage, actor) = if let Some((actor, obj)) = q
            .strip_prefix("why did ")
            .and_then(|s| s.split_once(" use "))
        {
            (obj, true, Some(actor))
        } else if let Some(obj) = q
            .strip_prefix("what is ")
            .and_then(|s| s.strip_suffix(" used for"))
        {
            (obj, true, None)
        } else {
            let obj = q
                .strip_prefix("what does ")
                .and_then(|s| s.strip_suffix(" mean"))
                .or_else(|| {
                    q.strip_prefix("what might ")
                        .and_then(|s| s.strip_suffix(" be"))
                })
                .or_else(|| q.strip_prefix("what is "))
                .or_else(|| q.strip_prefix("define "))?;
            (obj, false, None)
        };
        let target = clean_target(target)?;
        let word = match target.trim_matches(['“', '”', '"', '\'']) {
            "it" => self.focus.clone()?,
            w => w.to_string(),
        };
        let entries: Vec<_> = self.entries.iter().filter(|e| e.word == word).collect();
        if entries.is_empty() {
            return None;
        }
        self.focus = Some(word.clone());

        if !usage {
            let mut definitions = entries.iter().filter_map(|e| match &e.clue {
                Clue::Definition { article, meaning } => Some((article, meaning, &e.source)),
                _ => None,
            });
            if let Some((article, meaning, source)) = definitions.next() {
                if let Some((_, _, other)) = definitions.find(|(_, m, _)| *m != meaning) {
                    return Some((
                        format!("The passage gives more than one meaning for {word}."),
                        format!("{source} {other}"),
                    ));
                }
                return Some((
                    format!("In this passage, {article} {word} is {meaning}."),
                    source.clone(),
                ));
            }
        }
        let mut purposes = Vec::new();
        let mut sources = Vec::new();
        for entry in entries {
            if let Clue::Use {
                actor: name,
                purpose,
            } = &entry.clue
            {
                if actor.is_some_and(|a| a != name) {
                    continue;
                }
                sources.push(entry.source.as_str());
                if !purposes.contains(&purpose.as_str()) {
                    purposes.push(purpose.as_str());
                }
            }
        }
        if purposes.is_empty() {
            let reply = if actor.is_some() {
                "The passage doesn't say.".into()
            } else {
                format!("The passage doesn't say what the {word} is used for.")
            };
            return Some((
                reply,
                format!("I couldn't find a matching use of the {word} in the passage."),
            ));
        }
        let evidence = sources.join(" ");
        let purpose = purposes.join(" and to ");
        let reply = if !usage {
            format!("It might be something used to {purpose}.")
        } else if actor.is_some() {
            format!("To {purpose}.")
        } else {
            evidence.clone()
        };
        Some((reply, evidence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lists_and_negation_are_not_definitions() {
        assert!(extract("I packed a map, a compass, and a hat").is_none());
        assert!(extract("A mirlet is not a spoon").is_none());
        assert!(extract("Jo never used the mirlet to cook").is_none());
    }

    #[test]
    fn conflicting_definitions_keep_both_sources() {
        let story = "A dax is a boat. A dax is a sled.";
        let mut v = Vocabulary::parse(story).unwrap();
        let (answer, proof) = v.answer("what is a dax").unwrap();
        assert!(answer.contains("more than one meaning"));
        assert_eq!(proof, story);
    }

    #[test]
    fn it_requires_an_immediate_definition() {
        let mut v=Vocabulary::parse("A dax means a small shovel. Ivy used it to plant seeds. Ivy found a box. Ivy used it to store tools.").unwrap();
        assert_eq!(
            v.answer("why did ivy use the dax").unwrap(),
            (
                "To plant seeds.".into(),
                "Ivy used it to plant seeds.".into()
            )
        );
    }
}
