// answer/conversation.rs - Social chit-chat and reflective follow-ups.
//
// Everything is rule-based and deterministic: inputs are matched against small
// keyword sets, and statement follow-ups are produced by first/second-person
// pronoun swapping. `respond` handles social moves (greetings, thanks, identity,
// ...); `reflect` turns a first-person statement into a follow-up question.

/// A social/chit-chat reply for `lower` (already lowercased, punctuation
/// stripped), or None if it isn't social small talk.
pub fn respond(lower: &str) -> Option<String> {
    // Exact one-word/short moves first.
    match lower {
        "yes" | "yeah" | "yep" | "yup" | "sure" | "ok" | "okay" => return Some("Got it.".into()),
        "no" | "nope" | "nah" => return Some("All right.".into()),
        "sorry" | "my apologies" | "apologies" => return Some("No worries.".into()),
        _ => {}
    }

    // Greetings.
    if matches!(
        lower,
        "hello, lexi" | "hi, lexi" | "hey, lexi" | "hello again" | "hi again"
    ) {
        return Some("Hello! How's your day going?".into());
    }
    if starts_any(
        lower,
        &[
            "hello",
            "hi",
            "hey",
            "hiya",
            "howdy",
            "yo",
            "greetings",
            "good morning",
            "good afternoon",
            "good evening",
        ],
    ) {
        return Some("Hello! I'm Lexi. Ask me something, or give me a sentence to check.".into());
    }

    // Well-being check.
    if contains_any(
        lower,
        &[
            "how are you",
            "how's it going",
            "hows it going",
            "how are things",
            "how do you do",
        ],
    ) {
        return Some(
            "Running well — every pattern loaded and ready. What can I do for you?".into(),
        );
    }

    // "I'm fine / I'm good" responses to our own question.
    if contains_any(
        lower,
        &[
            "i am fine",
            "i'm fine",
            "i am good",
            "i'm good",
            "i am well",
            "i'm well",
        ],
    ) {
        return Some("Glad to hear it!".into());
    }

    // Identity.
    if contains_any(
        lower,
        &[
            "who are you",
            "what are you",
            "what is your name",
            "what's your name",
            "your name",
            "tell me about yourself",
        ],
    ) {
        return Some(
            "I'm Lexi, a rule-based grammar engine. I validate sentences and answer questions \
             about arithmetic, particle physics, the periodic table, and word meanings."
                .into(),
        );
    }

    // Questions about Lexi's own faculties: "do you have the ability to reason?",
    // "can you think?", "are you able to learn?", "do you understand me?".
    //
    // These are questions ABOUT LEXI, and before this branch existed they fell
    // all the way through to the knowledge-base path and got answered as if they
    // were about whatever was last discussed ("I don't have that information
    // about \"chicken\""). Describe the actual rule-based capabilities.
    if let Some(faculty) = self_faculty_query(lower) {
        return Some(format!(
            "No — I don't {faculty} the way a person does. I'm rule-based. I can remember facts, follow relationships and explain how I reached an answer."
        ));
    }

    // Capabilities / help.
    if contains_any(
        lower,
        &[
            "what can you do",
            "what do you do",
            "how can you help",
            "what can i ask",
            "can you help",
            "what are you capable of",
        ],
    ) {
        return Some(
            "Try: a sum (\"what is 12 * 7\"), a fact (\"what is a graviton\", \"what is helium\"), \
             a definition (\"what does brisk mean\"), or just any sentence and I'll tell you if \
             it's grammatical."
                .into(),
        );
    }

    // Thanks.
    if contains_any(
        lower,
        &[
            "thank you",
            "thanks",
            "thank u",
            "thx",
            "appreciate it",
            "cheers",
        ],
    ) {
        return Some("You're welcome!".into());
    }

    // Farewell.
    if starts_any(
        lower,
        &[
            "bye",
            "goodbye",
            "good night",
            "goodnight",
            "farewell",
            "see you",
            "see ya",
            "later",
        ],
    ) {
        return Some("Goodbye! Come back with more sentences to parse.".into());
    }

    None
}

/// Turn a grammatical first-person statement into a reflective follow-up
/// question, or None when the input isn't an "I ..." statement.
///
/// Callers should only invoke this once the statement has validated, so the
/// reflection is built on a well-formed clause.
pub fn reflect(lower: &str) -> Option<String> {
    // "I am happy" -> "Why are you happy?"
    for lead in ["i am ", "i'm "] {
        if let Some(rest) = lower.strip_prefix(lead) {
            return Some(format!("Why are you {}?", swap_person(rest)));
        }
    }

    // Verb-headed openers get a "Why do you ..." or "What makes you ..." frame.
    const WHY_VERBS: [&str; 9] = [
        "feel", "like", "love", "hate", "enjoy", "want", "need", "prefer", "miss",
    ];
    const WHAT_VERBS: [&str; 3] = ["think", "believe", "know"];

    if let Some(rest) = lower.strip_prefix("i ") {
        let verb = rest.split_whitespace().next().unwrap_or("");
        if WHY_VERBS.contains(&verb) {
            return Some(format!("Why do you {}?", swap_person(rest)));
        }
        if WHAT_VERBS.contains(&verb) {
            return Some(format!("What makes you {}?", swap_person(rest)));
        }
        // Any other first-person statement: a neutral invitation to continue.
        return Some("Tell me more about that.".into());
    }

    None
}

/// Swap first-person pronouns for second-person ones so a reflected clause reads
/// naturally ("my cat" -> "your cat", "me" -> "you").
pub(super) fn swap_person(s: &str) -> String {
    s.split_whitespace()
        .map(|w| match w {
            "i" => "you",
            "my" => "your",
            "mine" => "yours",
            "me" => "you",
            "myself" => "yourself",
            "our" => "your",
            "ours" => "yours",
            "ourselves" => "yourselves",
            "we" => "you",
            "am" => "are",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn starts_any(s: &str, needles: &[&str]) -> bool {
    needles
        .iter()
        .any(|n| s == *n || s.starts_with(&format!("{} ", n)))
}

fn contains_any(s: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| s.contains(n))
}

/// A question about one of Lexi's own cognitive faculties, returning the faculty
/// phrased for the reply ("reason", "think for yourself", ...).
///
/// Matched as a SECOND-PERSON ability frame plus a cognition verb, so it catches
/// "do you have the ability to reason", "can you think", "are you able to
/// learn", "do you know how to reason" without swallowing ordinary requests
/// ("can you define courage" is a capability request, not a faculty question).
fn self_faculty_query(lower: &str) -> Option<&'static str> {
    const ABILITY_FRAMES: &[&str] = &[
        "do you have the ability to",
        "do you have the capacity to",
        "are you able to",
        "are you capable of",
        "do you know how to",
        "can you actually",
        "can you really",
        "are you conscious",
        "are you sentient",
        "are you alive",
        "are you intelligent",
        "do you",
        "can you",
        "could you",
    ];
    const FACULTIES: &[(&str, &str)] = &[
        ("reason", "reason"),
        ("think", "think"),
        ("understand", "understand anything"),
        ("comprehend", "understand anything"),
        ("learn", "learn"),
        ("remember", "remember across turns"),
        ("feel", "feel anything"),
        ("believe", "believe anything"),
        ("imagine", "imagine anything"),
        ("dream", "dream"),
        ("infer", "infer anything"),
        ("reflect", "reflect"),
        ("conscious", "have any awareness"),
        ("sentient", "have any awareness"),
        ("aware", "have any awareness"),
        ("intelligent", "have real intelligence"),
        ("alive", "have any awareness"),
    ];
    if !ABILITY_FRAMES.iter().any(|f| lower.contains(f)) {
        return None;
    }
    FACULTIES
        .iter()
        .find(|(word, _)| {
            lower
                .split_whitespace()
                .any(|w| w.trim_matches(|c: char| !c.is_alphanumeric()) == *word)
        })
        .map(|(_, phrase)| *phrase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faculty_questions_get_a_straight_answer() {
        // Questions about Lexi itself must never fall through to the knowledge
        // base — that produced "I don't have that information about \"chicken\""
        // for "do you have the ability to reason?".
        for q in [
            "do you have the ability to reason",
            "can you think",
            "are you able to learn",
            "are you conscious",
            "do you understand me",
        ] {
            let r = respond(q).unwrap_or_else(|| panic!("no reply for {q:?}"));
            assert!(r.starts_with("No —"), "{q:?} -> {r}");
            assert!(r.contains("rule-based"), "{q:?} -> {r}");
        }
    }

    #[test]
    fn polite_requests_are_not_faculty_questions() {
        // "can you" also opens an ordinary request. These must fall through so
        // the knowledge-base path can answer them.
        for q in ["can you define courage", "could you look up helium"] {
            assert!(
                self_faculty_query(q).is_none(),
                "{q:?} misread as a faculty question"
            );
        }
    }

    #[test]
    fn capability_and_identity_questions_still_route_correctly() {
        assert!(respond("what can you do").is_some_and(|r| r.contains("Try:")));
        assert!(respond("who are you").is_some_and(|r| r.contains("I'm Lexi")));
    }
}

/// Conversational preferences and feelings stay in this session. A "because"
/// response belongs to the question Lexi just asked.
#[derive(Debug, Clone, Default)]
pub(super) struct SmallTalk {
    introduction: Option<String>,
    like: Option<String>,
    reason: Option<String>,
    awaiting: Option<String>,
}

impl SmallTalk {
    pub fn forget(&mut self, subject: &str) -> bool {
        self.awaiting = None;
        let mut removed = false;
        if self
            .introduction
            .as_ref()
            .is_some_and(|name| super::mentions(name, subject))
        {
            self.introduction = None;
            removed = true;
        }
        if [&self.like, &self.reason]
            .into_iter()
            .flatten()
            .any(|text| super::mentions(text, subject))
        {
            self.like = None;
            self.reason = None;
            removed = true;
        }
        removed
    }

    pub fn preference(&self) -> Option<String> {
        let intro = self
            .introduction
            .as_ref()
            .map(|name| format!("You introduced yourself as {name}."));
        let Some(item) = self.like.as_ref() else {
            return intro;
        };
        let reason = self
            .reason
            .as_ref()
            .map(|r| format!(" because {r}"))
            .unwrap_or_default();
        let start = intro.map(|s| s + " ").unwrap_or_default();
        Some(format!("{start}You said you like {item}{reason}."))
    }

    pub fn end_follow_up(&mut self) {
        self.awaiting = None;
    }

    pub fn respond(&mut self, raw: &str, lower: &str) -> Option<String> {
        let awaiting = self.awaiting.take();
        if lower == "what do you think of grammar" || lower == "what do you think about grammar" {
            return Some("Grammar helps me work out who did what. Give me a sentence starting with “Analyze” and I'll show you how.".into());
        }
        if let Some(pair) = lower
            .strip_prefix("which is better, ")
            .and_then(|p| p.split_once(" or "))
        {
            return Some(format!(
                "What matters most to you when choosing between {} and {}?",
                pair.0, pair.1
            ));
        }
        if ["my name is ", "i am called ", "call me "]
            .iter()
            .any(|p| lower.starts_with(p))
        {
            self.introduction = None;
        }
        if matches!(lower, "what is my name" | "what's my name" | "who am i") {
            if let Some(name) = &self.introduction {
                return Some(format!("You're {name}."));
            }
        }
        let (intro, follow_up) = raw.split_once(". ").unwrap_or((raw, ""));
        let intro = intro.trim_end_matches(['.', '!']).trim();
        if let Some(name) = ["I'm ", "I’m ", "I am "]
            .iter()
            .find_map(|p| intro.strip_prefix(p))
            .or_else(|| intro.strip_suffix(" is my name"))
        {
            if name.starts_with(char::is_uppercase)
                && name.chars().all(char::is_alphabetic)
                && name.len() <= 40
                && !matches!(
                    name.to_lowercase().as_str(),
                    "happy"
                        | "sad"
                        | "thirsty"
                        | "hungry"
                        | "cold"
                        | "tired"
                        | "fine"
                        | "good"
                        | "excited"
                        | "nervous"
                        | "well"
                        | "ok"
                        | "okay"
                )
            {
                let extra = if follow_up.is_empty() {
                    String::new()
                } else {
                    let rest = super::normalize(follow_up);
                    let activity = rest.strip_prefix("i just got back from ")?;
                    let activity = activity
                        .strip_prefix("a ")
                        .or_else(|| activity.strip_prefix("an "))?;
                    if follow_up
                        .trim_end_matches(['.', '!'])
                        .contains(['?', '.', '!'])
                        || activity.is_empty()
                        || activity.split_whitespace().count() > 6
                    {
                        return None;
                    }
                    format!(" How was your {activity}?")
                };
                self.introduction = Some(name.into());
                return Some(format!("Nice to meet you, {name}.{extra}"));
            }
        }
        if matches!(lower, "what about you" | "how about you" | "and you") {
            return Some(if let Some(item) = &self.like {
                format!(
                    "I don't have personal tastes, but I can explore {item} with you. What would you like to know?"
                )
            } else {
                "I'm here and ready to chat. What's on your mind?".into()
            });
        }
        if raw.ends_with('?') && lower.starts_with("i ") {
            return None;
        }
        if let Some(item) = awaiting
            .as_ref()
            .filter(|item| self.like.as_ref() == Some(*item))
        {
            if !raw.contains('?')
                && [
                    "they are ",
                    "they're ",
                    "it is ",
                    "it's ",
                    "it gives ",
                    "it helps ",
                    "it makes ",
                    "they make ",
                    "they give ",
                    "they help ",
                ]
                .iter()
                .any(|prefix| lower.starts_with(prefix))
            {
                let lower = swap_person(lower);
                self.reason = Some(lower.clone());
                return Some(format!("So you like {item} because {lower}."));
            }
        }
        if let Some(reason) = lower.strip_prefix("because ") {
            let Some(subject) = awaiting else {
                return Some("What does that explain?".into());
            };
            let why = swap_person(reason);
            if self.like.as_ref() == Some(&subject) {
                self.reason = Some(why.clone());
                return Some(format!(
                    "So you like {subject} because {why}. What else do you enjoy?"
                ));
            }
            return Some(format!(
                "So you're {subject} because {why}. How did that come about?"
            ));
        }
        if matches!(
            lower,
            "what do i like" | "what do i enjoy" | "what did i say i like"
        ) {
            return Some(match &self.like {
                Some(item) => format!("You said you like {item}."),
                None => "I don't know yet. What do you enjoy?".into(),
            });
        }
        if let Some(item) = lower
            .strip_prefix("why do i like ")
            .or_else(|| lower.strip_prefix("why do i enjoy "))
        {
            let item = if matches!(item, "it" | "that") {
                self.like.as_deref()?
            } else {
                item
            };
            if self.like.as_deref() == Some(item) {
                return Some(self.reason.as_ref().map_or_else(
                    || {
                        self.awaiting = Some(item.into());
                        format!("You haven't told me why yet. What do you like about {item}?")
                    },
                    |r| format!("You said it's because {r}."),
                ));
            }
        }
        if let Some(item) = lower.strip_prefix("do you like ") {
            return Some(if self.like.as_deref() == Some(item) {
                format!("I don't have personal preferences. You mentioned that you like {item}.")
            } else {
                format!("I don't have personal preferences. What do you think of {item}?")
            });
        }
        let statement = lower.strip_prefix("actually, ").unwrap_or(lower);
        if !raw.contains('?') {
            if let Some(item) = [
                "i don't like ",
                "i no longer like ",
                "i don't enjoy ",
                "i do not like ",
            ]
            .iter()
            .find_map(|prefix| statement.strip_prefix(prefix))
            {
                let item = item.strip_suffix(" anymore").unwrap_or(item);
                if let Some(previous) = &self.like {
                    if item == previous || matches!(item, "it" | "that") {
                        let previous = self.like.take()?;
                        self.reason = None;
                        return Some(format!(
                            "Okay, I'll stop saying you like {previous}. What do you enjoy now?"
                        ));
                    }
                }
            }
        }
        let lower = if raw.contains('?') { lower } else { statement };
        if let Some(item) = lower
            .strip_prefix("i like ")
            .or_else(|| lower.strip_prefix("i really like "))
            .or_else(|| lower.strip_prefix("i really enjoy "))
            .or_else(|| lower.strip_prefix("i enjoy "))
        {
            if item.is_empty() || item.len() > 120 {
                return None;
            }
            let (item, reason) = item
                .split_once(" because ")
                .map_or((item, None), |(i, r)| (i, Some(swap_person(r))));
            if self.like.as_deref() == Some(item) && reason.is_none() && self.reason.is_some() {
                return Some(format!("What else do you enjoy besides {item}?"));
            }
            self.like = Some(item.to_owned());
            self.reason = reason;
            if self.reason.is_some() {
                return Some(format!("What else do you enjoy besides {item}?"));
            }
            self.awaiting = Some(item.into());
            return Some(format!("What do you like about {item}?"));
        }
        if let Some(mood) = lower
            .strip_prefix("i am ")
            .or_else(|| lower.strip_prefix("i'm "))
        {
            if matches!(
                mood.split_whitespace().next(),
                Some("happy" | "excited" | "sad" | "worried" | "tired" | "nervous" | "proud")
            ) {
                self.awaiting = Some(mood.to_owned());
                return Some(format!("Why are you {mood}?"));
            }
        }
        None
    }
}
