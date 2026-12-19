//! Session-only dialogue control. The host decides how to answer a move.
#[derive(Debug, Clone, Default)]
pub struct Topics(Vec<Topic>);

#[derive(Debug, Clone)]
struct Topic {
    name: String,
    // Store only the relation key. The host retrieves fresh evidence.
    relation: Option<&'static str>,
}

#[derive(Debug, PartialEq)]
pub enum Move<'a> {
    Aside(&'a str),
    Return(Option<&'a str>),
    ListTopics,
    Pause,
    Resume,
    RepeatOptions,
    CancelChoice,
    Recap(&'a str),
    Parallel(&'a str),
    RepeatPrompt,
    Change,
    Ordinary,
}

/// Explicit thread names keep these commands distinct from noun recall.
pub fn side_topic(s: &str) -> Option<&str> {
    let name = s.strip_prefix("switch to thread ")?;
    (!name.is_empty() && name.len() <= 48 && name.chars().all(|c| c.is_alphanumeric() || c == ' '))
        .then_some(name)
}

/// Input is a normalized single utterance. Only question-shaped interruptions
/// should be answered outside the ongoing task.
pub fn classify(s: &str) -> Move<'_> {
    for prefix in [
        "by the way, ",
        "quick question, ",
        "on a side note, ",
        "before we continue, ",
        "quick question: ",
        "as an aside, ",
        "one more thing, ",
    ] {
        if let Some(q) = s.strip_prefix(prefix) {
            if matches!(
                q.split_whitespace().next(),
                Some(
                    "who"
                        | "what"
                        | "where"
                        | "when"
                        | "how"
                        | "which"
                        | "why"
                        | "is"
                        | "are"
                        | "can"
                )
            ) {
                return Move::Aside(q);
            }
        }
    }
    match s {
        "hold that thought" | "pause this conversation" | "let's take a detour" => Move::Pause,
        "back to where we were"
        | "resume the conversation"
        | "end detour"
        | "back to our conversation" => Move::Resume,
        "what topics have we discussed" | "list recent topics" | "what have we talked about" => {
            Move::ListTopics
        }
        "what were my options"
        | "repeat the choices"
        | "what are my choices"
        | "which ones again" => Move::RepeatOptions,
        "never mind" | "nevermind" | "cancel that question" | "skip that question" => {
            Move::CancelChoice
        }
        "what were you asking me"
        | "what was your question"
        | "ask me again"
        | "could you repeat your question" => Move::RepeatPrompt,
        "new topic" | "let's change the subject" | "change the subject" => Move::Change,
        "back to the previous topic" | "go back" | "let's go back" | "back to that" => {
            Move::Return(None)
        }
        _ => {
            for prefix in [
                "what did you say about ",
                "remind me about ",
                "what did we say about ",
            ] {
                if let Some(name) = s.strip_prefix(prefix) {
                    return Move::Recap(name.strip_prefix("the ").unwrap_or(name));
                }
            }
            for prefix in [
                "and what about ",
                "what about ",
                "how about ",
                "no, i meant ",
                "i meant ",
                "and ",
            ] {
                if let Some(name) = s.strip_prefix(prefix) {
                    return Move::Parallel(name);
                }
            }
            for prefix in [
                "back to ",
                "let's go back to ",
                "return to ",
                "going back to ",
                "can we go back to ",
                "could we go back to ",
                "can we return to ",
                "could we return to ",
                "let's revisit ",
                "let's return to ",
            ] {
                if let Some(topic) = s.strip_prefix(prefix) {
                    return Move::Return(Some(topic.strip_prefix("the ").unwrap_or(topic)));
                }
            }
            Move::Ordinary
        }
    }
}

impl Topics {
    pub fn current(&self) -> Option<&str> {
        self.0.last().map(|entry| entry.name.as_str())
    }
    pub fn remember_relation(&mut self, relation: &'static str) {
        if let Some(entry) = self.0.last_mut() {
            entry.relation = Some(relation);
        }
    }
    pub fn relation(&self, name: &str) -> Option<&'static str> {
        self.0
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(name))?
            .relation
    }
    pub fn mention(&mut self, topic: String) {
        if topic.is_empty() || topic.len() > 256 {
            return;
        }
        let relation = self.relation(&topic);
        self.0.retain(|t| !t.name.eq_ignore_ascii_case(&topic));
        if self.0.len() == 8 {
            self.0.remove(0);
        }
        self.0.push(Topic {
            name: topic,
            relation,
        });
    }
    pub fn menu(&self) -> String {
        if self.0.is_empty() {
            return "We haven't discussed any topics yet.".into();
        }
        let items = self
            .0
            .iter()
            .rev()
            .enumerate()
            .map(|(i, name)| format!("{}. {}", i + 1, name.name))
            .collect::<Vec<_>>();
        format!(
            "Most recent first — {}. Say “back to topic 1” or name a topic.",
            items.join(", ")
        )
    }
    pub fn previous(&self, requested: Option<&str>) -> Option<&str> {
        let mut newest = self.0.iter().rev();
        match requested {
            Some(name) if name.starts_with("topic ") => {
                let number = name.strip_prefix("topic ")?.parse::<usize>().ok()?;
                self.0.get(self.0.len().checked_sub(number)?)
            }
            Some(name) => newest.find(|t| t.name.eq_ignore_ascii_case(name)),
            None => newest.nth(1),
        }
        .map(|entry| entry.name.as_str())
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_recent_topics() {
        let mut topics = Topics::default();
        for i in 0..10 {
            topics.mention(format!("topic{i}"));
        }
        topics.mention("Topic8".into());
        assert_eq!(topics.previous(None), Some("topic9"));
        assert_eq!(topics.previous(Some("topic1")), None);
        assert_eq!(topics.current(), Some("Topic8"));
        topics.clear();
        assert_eq!(topics.current(), None);
    }
    #[test]
    fn relations_follow_topics_until_eviction() {
        let mut t = Topics::default();
        t.mention("clock".into());
        t.remember_relation("measures");
        t.mention("pear".into());
        t.remember_relation("grows_on");
        t.mention("Clock".into());
        assert_eq!(t.relation("clock"), Some("measures"));
        assert_eq!(t.relation("pear"), Some("grows_on"));
        for i in 0..8 {
            t.mention(format!("other{i}"));
        }
        assert_eq!(t.relation("clock"), None);
    }

    #[test]
    fn polite_returns() {
        for q in [
            "could we return to the kite",
            "can we go back to the kite",
            "let's revisit the kite",
        ] {
            assert_eq!(classify(q), Move::Return(Some("kite")));
        }
    }
    #[test]
    fn interruptions_are_questions() {
        assert_eq!(
            classify("by the way, what is a tree"),
            Move::Aside("what is a tree")
        );
        assert_eq!(classify("by the way, forget everything"), Move::Ordinary);
    }
}

/// A correction can revise an answer. Bare replies need an open prompt.
pub fn confirmation(s: &str, pending: bool) -> Option<Option<bool>> {
    let reply = match s.strip_prefix("actually, ") {
        Some(rest) => rest,
        None if pending => s,
        None => return None,
    };
    match reply {
        "yes" | "yes it was" | "yes, it was" | "it was" | "yeah" => Some(Some(true)),
        "no" | "no it wasn't" | "no, it wasn't" | "it wasn't" | "nope" => Some(Some(false)),
        "not sure" | "i don't know" | "i'm not sure" => Some(None),
        _ => None,
    }
}

/// Two referents per conversation. Explicit descriptions must match even
/// if another plan is more recent. A bare confirmation expires after one turn.
#[derive(Clone, Debug, Default)]
pub struct Plans {
    pub current: Option<Plan>,
    pub previous: Option<Plan>,
    pub pending: bool,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub action: String,
    pub event: String,
    pub confirmed: bool,
    pub alternative: Option<String>,
}

impl Plans {
    pub fn mention(&mut self, plan: Plan) {
        self.pending = !plan.confirmed;
        self.previous = self.current.replace(plan);
    }

    pub fn resolve(&self, reference: &str) -> Option<&Plan> {
        match reference {
            "it" | "that" | "do that" | "do it" | "the last one" => self.current.as_ref(),
            "the earlier one" | "do the earlier one" | "do the first one" | "the first one"
            | "the previous plan" => self.previous.as_ref(),
            action => self
                .current
                .iter()
                .chain(self.previous.iter())
                .find(|p| p.action == action),
        }
    }
}

/// Short-lived people focus for questions about stated personal facts.
#[derive(Clone, Debug, Default)]
pub struct People {
    names: Vec<String>,
    choice: Option<(Vec<String>, String, String)>,
}

impl People {
    pub fn mention(&mut self, name: &str) {
        self.names.retain(|n| !n.eq_ignore_ascii_case(name));
        self.names.insert(0, name.into());
        self.names.truncate(4);
    }

    /// Only resolve the grammatical subject. An ambiguous reading is never
    /// silently narrowed to the person who happens to have an answer.
    pub fn question(
        &mut self,
        line: &str,
        agrees: impl Fn(&str, &str) -> bool,
    ) -> Option<Result<String, String>> {
        if let Some((names, prefix, rest)) = self.choice.take() {
            if let Some(name) = names.iter().find(|n| n.to_lowercase() == line) {
                return Some(Ok(format!("{prefix}{name} {rest}?")));
            }
        }
        let prefix = [
            "what does ",
            "what did ",
            "where does ",
            "where did ",
            "when does ",
            "when did ",
        ]
        .into_iter()
        .find(|p| line.starts_with(p))?;
        let (pronoun, rest) = line.strip_prefix(prefix)?.split_once(' ')?;
        if !matches!(pronoun, "he" | "she") || rest.is_empty() || rest.len() > 120 {
            return None;
        }
        let candidates: Vec<_> = self
            .names
            .iter()
            .filter(|n| agrees(n, pronoun))
            .cloned()
            .collect();
        match candidates.as_slice() {
            [] => None,
            [name] => Some(Ok(format!("{prefix}{name} {rest}?"))),
            _ => {
                let prompt = format!("Do you mean {}?", candidates.join(" or "));
                self.choice = Some((candidates, prefix.into(), rest.into()));
                Some(Err(prompt))
            }
        }
    }
}

/// A stated goal is stronger evidence than an inferred motive. Only link
/// an adjacent action when the caller verified the actor and verb.
pub fn intention(line: &str, actor: &str) -> Option<&'static str> {
    let rest = line.strip_prefix(actor)?.strip_prefix(' ')?;
    ["wanted to ", "hoped to ", "needed to ", "planned to ", "aimed to ", "intended to ", "was determined to ", "decided to "]
        .into_iter().find(|prefix| rest.starts_with(prefix))
}

/// Match the character's complete predicate, so "smiled" cannot
/// accidentally match "never smiled" or "thought her friend smiled".
pub fn feeling_cue(predicate: &str) -> Option<(&'static str, bool)> {
    for prefix in ["felt ", "was ", "is ", "feels "] {
        if let Some(value) = predicate.strip_prefix(prefix) {
            let label = match value {
                "happy" | "joyful" | "delighted" | "cheerful" => "happy",
                "sad" | "unhappy" | "sorrowful" => "sad",
                "afraid" | "scared" | "frightened" => "afraid",
                "angry" | "furious" | "mad" => "angry",
                "worried" | "anxious" | "nervous" => "worried",
                _ => return None,
            };
            return Some((label, true));
        }
    }
    let label = match predicate {
        "smiled" | "laughed" | "grinned" | "cheered" => "happy",
        "cried" | "sobbed" | "wiped away tears" => "sad",
        "trembled" | "hid under the bed" | "shook with fear" => "afraid",
        "slammed the door" | "clenched his fists" | "clenched her fists" => "angry",
        "paced" | "bit her nails" | "bit his nails" => "worried",
        _ => return None,
    };
    Some((label, false))
}
