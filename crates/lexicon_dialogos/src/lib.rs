//! Session-only dialogue control. The host decides how to answer a move.
#[derive(Debug, Clone, Default)]
pub struct Topics(Vec<String>);

#[derive(Debug, PartialEq)]
pub enum Move<'a> {
    Aside(&'a str),
    Return(Option<&'a str>),
    ListTopics,
    RepeatPrompt,
    Change,
    Ordinary,
}

/// Input is a normalized single utterance. Only question-shaped interruptions
/// should be answered outside the ongoing task.
pub fn classify(s: &str) -> Move<'_> {
    for prefix in [
        "by the way, ",
        "quick question, ",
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
        "what topics have we discussed" | "list recent topics" | "what have we talked about" => {
            Move::ListTopics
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
            for prefix in ["back to ", "let's go back to ", "return to "] {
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
        self.0.last().map(String::as_str)
    }
    pub fn mention(&mut self, topic: String) {
        if topic.is_empty() || topic.len() > 256 {
            return;
        }
        self.0.retain(|t| !t.eq_ignore_ascii_case(&topic));
        if self.0.len() == 8 {
            self.0.remove(0);
        }
        self.0.push(topic);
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
            .map(|(i, name)| format!("{}. {name}", i + 1))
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
            Some(name) => newest.find(|t| t.eq_ignore_ascii_case(name)),
            None => newest.nth(1),
        }
        .map(String::as_str)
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
    fn interruptions_are_questions() {
        assert_eq!(
            classify("by the way, what is a tree"),
            Move::Aside("what is a tree")
        );
        assert_eq!(classify("by the way, forget everything"), Move::Ordinary);
    }
}
