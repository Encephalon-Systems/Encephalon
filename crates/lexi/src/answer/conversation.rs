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

    // Lexi's own tastes: "What's your favorite color?" printed the
    // dictionary entry for "color". Rule-based, so it has none — say so and
    // turn the question back.
    if contains_any(lower, &["your favorite", "your favourite", "your fave"]) {
        return Some("I don't have favourites — I'm rule-based. What's yours?".into());
    }

    // "Tell me a joke." was answered "Noted — a valid statement."
    if contains_any(
        lower,
        &["tell me a joke", "tell a joke", "know any jokes", "know a joke", "say something funny", "make me laugh"],
    ) {
        return Some(
            "What's the difference between a cat and a comma? A cat has claws at the end of \
             its paws; a comma is a pause at the end of a clause."
                .into(),
        );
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
        // Memory is the one faculty Lexi HAS: facts persist between sessions,
        // so "No — I don't remember" was simply false.
        if faculty == "remember across turns" {
            return Some(
                "Yes — I keep the facts you tell me and save them between sessions. Ask “what do you remember about me?” to see them.".into(),
            );
        }
        // "Do you understand me?" asks whether Lexi is FOLLOWING, and it is:
        // each sentence is parsed and its facts kept. Saying "No" there told
        // the user they were not being understood, which is false.
        if faculty == "understand anything" && follows_the_user(lower) {
            return Some(
                "Yes, in my way — I parse each sentence you write, check its grammar and keep the facts it states. I don't understand things the way a person does, so if I get something wrong, ask “why?” and I'll show you how I read it.".into(),
            );
        }
        return Some(format!(
            "No — I don't {faculty} the way a person does. I'm rule-based. I can remember facts, follow relationships and explain how I reached an answer."
        ));
    }

    // Asked for an OPINION ("Why do you think people get stressed?", "Do
    // you think it will rain?", "What's your opinion of jazz?"). Lexi has
    // none, and says so rather than "I can't answer that one".
    if contains_any(lower, &["do you think", "do you believe", "your opinion", "your view on", "your thoughts on"])
        && self_faculty_query(lower).is_none()
    {
        return Some(
            "I don't have opinions of my own — I'm rule-based. I can tell you what I know: try “what is …?”, or teach me something.".into(),
        );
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
        return Some(FAREWELL.into());
    }

    None
}

const FAREWELL: &str = "Goodbye! It was nice talking with you.";

/// Lexi's stock farewell — a reply Lingua may word its own way.
pub(super) fn is_farewell(reply: &str) -> bool {
    reply == FAREWELL
}

/// A reflection built from a TEMPLATE ("Why are you tired?", "What makes you
/// think so?", "It does sound like a lovely day!"): the rules had a frame,
/// not something to say, so Lingua may word the turn instead. The sympathetic
/// replies ("I'm sorry to hear…") are not templates in this sense — they
/// carry what the rules made of the remark — and are never handed over.
pub(super) fn is_template_reflection(reply: &str) -> bool {
    ["Why are you ", "Why do you ", "What makes you "]
        .iter()
        .any(|p| reply.starts_with(p) && reply.ends_with('?'))
        || reply.starts_with("It does sound like ") && reply.ends_with('!')
}

/// Turn a grammatical first-person statement into a reflective follow-up
/// question, or None when the input isn't an "I ..." statement.
///
/// Callers should only invoke this once the statement has validated, so the
/// reflection is built on a well-formed clause.
pub fn reflect(lower: &str) -> Option<String> {
    // "What a beautiful day it is!" — an exclamative shares the feeling.
    for (lead, article) in [("what a ", "a"), ("what an ", "an")] {
        if let Some(rest) = lower.strip_prefix(lead) {
            let phrase = [" it is", " this is", " that is", " it was", " that was"]
                .iter()
                .find_map(|tail| rest.strip_suffix(tail))
                .unwrap_or(rest)
                .trim();
            if !phrase.is_empty() {
                return Some(format!("It does sound like {article} {phrase}!"));
            }
        }
    }
    if let Some(r) = reflect_possession_state(lower).or_else(|| reflect_return(lower)) {
        return Some(r);
    }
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

/// "My legs are really sore." -> "I'm sorry to hear your legs are sore."
/// A state of something of the speaker's, said with a feeling the sentiment
/// table KNOWS — a neutral adjective ("my car is blue") is a fact, not news
/// to react to, and gets None. Degree words are dropped from the echo.
fn reflect_possession_state(lower: &str) -> Option<String> {
    use lexicon_grammaticae::SentimentAnalyzer;
    const DEGREE: &[&str] = &["really", "very", "so", "quite", "pretty", "extremely", "super", "a", "bit", "little", "kind", "of"];
    let s = lower.trim_end_matches(['.', '!']).trim();
    let rest = s.strip_prefix("my ")?;
    let (thing, verb, state) = [" is ", " are ", " feels ", " feel "]
        .iter()
        .find_map(|v| rest.split_once(v).map(|(a, b)| (a, v.trim(), b)))?;
    if thing.split_whitespace().count() > 2 {
        return None;
    }
    let words: Vec<&str> = state.split_whitespace().skip_while(|w| DEGREE.contains(w)).collect();
    let [adj] = words.as_slice() else { return None };
    let score = SentimentAnalyzer::new().analyze_word(adj);
    if score <= -0.5 {
        Some(format!("I'm sorry to hear your {thing} {verb} {adj}."))
    } else if score >= 0.5 {
        Some(format!("That's good to hear — your {thing} {verb} {adj}!"))
    } else {
        None
    }
}

/// "I just got back from a long hike in the mountains." -> "How was the
/// hike?" A return from an outing names the outing; ask about it rather than
/// the blank "Tell me more about that."
fn reflect_return(lower: &str) -> Option<String> {
    const LEADS: &[&str] = &[
        "i just got back from ", "i got back from ", "i just came back from ", "i came back from ",
        "i just returned from ", "i returned from ", "i'm back from ", "i am back from ", "i just finished ",
        "i finished ",
    ];
    let s = lower.trim_end_matches(['.', '!']).trim();
    let rest = LEADS.iter().find_map(|l| s.strip_prefix(l))?;
    // The outing ends at its first preposition: "a long hike IN the mountains".
    const PREPS: &[&str] = &["in", "at", "on", "with", "to", "near", "by", "through", "around", "for", "and"];
    let phrase: Vec<&str> = rest.split_whitespace().take_while(|w| !PREPS.contains(w)).collect();
    let head = *phrase.last()?;
    if phrase.len() > 4 || !phrase.first().is_some_and(|d| matches!(*d, "a" | "an" | "the" | "my" | "our")) {
        return None;
    }
    Some(format!("Welcome back! How was the {head}?"))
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

/// "do you understand me", "do you understand what I mean", or bare "do you
/// understand": a check that Lexi is following, not a question about minds.
fn follows_the_user(lower: &str) -> bool {
    let q = lower.trim_end_matches(['?', '.', '!']).trim();
    let Some(rest) = ["do you understand", "can you understand", "do you comprehend", "you understand"]
        .iter()
        .find_map(|p| q.strip_prefix(p))
    else {
        return false;
    };
    let rest = rest.trim();
    rest.is_empty()
        || ["me", "me now", "what i'm saying", "what i am saying", "what i mean", "what i said", "what i'm asking", "what i am asking", "my question", "that", "this"]
            .contains(&rest)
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
    // A wh-question ASKS for an opinion or an explanation ("Why do you think
    // people get stressed?", "What do you think of it?"), and "do you think
    // it will rain?" asks for a view on its CLAUSE — neither is about Lexi's
    // faculties, and both drew "No — I don't think the way a person does."
    let words: Vec<&str> = lower
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''))
        .collect();
    const WH: &[&str] = &["why", "what", "how", "who", "when", "where", "which", "whom", "whose"];
    if words.first().is_some_and(|w| WH.contains(w)) {
        return None;
    }
    if let Some(i) = words.iter().position(|w| matches!(*w, "think" | "believe" | "feel" | "imagine" | "suppose")) {
        let rest = &words[i + 1..];
        let about_self = rest.is_empty()
            || rest.len() <= 2
            || matches!(rest.first(), Some(&("anything" | "like" | "for" | "at" | "independently" | "for yourself")));
        if !about_self {
            return None;
        }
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
            "do you understand the way people do",
        ] {
            let r = respond(q).unwrap_or_else(|| panic!("no reply for {q:?}"));
            assert!(r.starts_with("No —"), "{q:?} -> {r}");
            assert!(r.contains("rule-based"), "{q:?} -> {r}");
        }
    }

    #[test]
    fn being_followed_is_not_a_question_about_minds() {
        for q in ["do you understand me", "do you understand me?", "do you understand what i mean", "do you understand"] {
            let r = respond(q).unwrap_or_else(|| panic!("no reply for {q:?}"));
            assert!(r.starts_with("Yes, in my way"), "{q:?} -> {r}");
        }
        // Understanding as a faculty is still answered honestly.
        let r = respond("can you really understand anything").unwrap();
        assert!(r.starts_with("No —"), "{r}");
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

/// "climbing on weekends" is the activity climbing: WHEN or HOW OFTEN it is
/// done is not part of what is liked, and kept it made "What do you like
/// about climbing on weekends?" and a list of likes nobody would say.
fn without_when(item: &str) -> &str {
    const WHEN: &[&str] = &[
        " on weekends", " on the weekend", " on the weekends", " at the weekend",
        " at weekends", " in my free time", " in my spare time", " every day",
        " every week", " every weekend", " every morning", " every evening",
        " most days", " sometimes", " a lot", " so much", " very much", " a little",
    ];
    WHEN.iter()
        .find_map(|w| item.strip_suffix(w))
        .filter(|rest| !rest.trim().is_empty())
        .unwrap_or(item)
}

/// Conversational preferences are saved separately from facts. A "because"
/// response belongs to the question Lexi just asked.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct SmallTalk {
    introduction: Option<String>,
    interests: Vec<Interest>,
    awaiting: Option<FollowUp>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct Interest {
    item: String,
    reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum FollowUp {
    Interest(usize),
    Mood(String),
    Interview,
    Outing(String, String),
}

impl SmallTalk {
    pub fn valid(&self) -> bool {
        self.interests.len() <= 16
            && !matches!(self.awaiting, Some(FollowUp::Interest(i)) if i >= self.interests.len())
    }

    pub fn resume(&self) -> Option<String> {
        Some(match &self.awaiting {
            Some(FollowUp::Interest(i)) => {
                format!("What do you like about {}?", self.interests.get(*i)?.item)
            }
            Some(FollowUp::Mood(mood)) => format!(
                "You mentioned feeling {}. How are you feeling now?",
                mood.strip_prefix("feeling ").unwrap_or(mood)
            ),
            Some(FollowUp::Outing(person, item)) => super::social::outing_question(person, item),
            Some(FollowUp::Interview) => {
                "We were talking about an interview. Would you like a tip for preparing?".into()
            }
            None => {
                let Some(interest) = self.interests.last() else {
                    return self.preference();
                };
                match &interest.reason {
                    Some(r) => format!("You said you like {} because {r}.", interest.item),
                    None => format!("You said you like {}.", interest.item),
                }
            }
        })
    }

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
        let count = self.interests.len();
        self.interests.retain(|i| {
            !super::mentions(&i.item, subject)
                && !i
                    .reason
                    .as_ref()
                    .is_some_and(|r| super::mentions(r, subject))
        });
        removed || count != self.interests.len()
    }

    /// The name from an introduction ("I'm Tomás."), if one was made.
    pub(super) fn introduction(&self) -> Option<&str> {
        self.introduction.as_deref()
    }

    pub fn preference(&self) -> Option<String> {
        let mut details = Vec::new();
        if let Some(name) = &self.introduction {
            details.push(format!("You introduced yourself as {name}."));
        }
        for interest in &self.interests {
            let reason = interest
                .reason
                .as_ref()
                .map(|r| format!(" because {r}"))
                .unwrap_or_default();
            details.push(format!("You said you like {}{reason}.", interest.item));
        }
        (!details.is_empty()).then(|| details.join(" "))
    }

    fn index(&self, item: &str) -> Option<usize> {
        if matches!(item, "it" | "that") {
            self.interests.len().checked_sub(1)
        } else {
            self.interests.iter().position(|i| i.item == item)
        }
    }

    pub fn repeat_prompt(&self) -> Option<String> {
        match self.awaiting.as_ref()? {
            FollowUp::Interest(i) => Some(super::social::interest(
                &self.interests.get(*i)?.item,
                self.introduction.as_deref(),
            )),
            _ => self.resume(),
        }
    }

    pub fn end_follow_up(&mut self) {
        self.awaiting = None;
    }

    pub fn respond(&mut self, raw: &str, lower: &str) -> Option<String> {
        let awaiting = self.awaiting.take();
        if let Some((person, item)) = super::social::outing(raw) {
            let question = super::social::outing_question(&person, &item);
            self.awaiting = Some(FollowUp::Outing(person, item));
            return Some(question);
        }
        if let Some(FollowUp::Outing(person, item)) = &awaiting {
            match lower.replace(',', "").as_str() {
                "yes" | "yes we did" | "we did" | "it was great" => {
                    return Some(format!("What was the best part of {item} with {person}?"));
                }
                "no" | "no we didn't" | "we didn't" => {
                    return Some(format!(
                        "What went wrong when you went {item} with {person}?"
                    ));
                }
                _ => {}
            }
        }
        if matches!(awaiting, Some(FollowUp::Interview))
            && matches!(
                lower,
                "yes" | "yes please" | "do you have any advice" | "any tips" | "any advice"
            )
        {
            return Some("Try practicing a short example of a problem you solved. What was the problem, what did you do, and what changed?".into());
        }
        if !raw.contains('?') && matches!(awaiting, Some(FollowUp::Mood(_))) {
            let cause = lower.strip_prefix("because ").unwrap_or(lower);
            if [
                "i have a job interview",
                "i have an interview",
                "i've got a job interview",
            ]
            .iter()
            .any(|prefix| {
                matches!(
                    cause.strip_prefix(prefix),
                    Some("" | " today" | " tomorrow" | " next week")
                )
            }) {
                self.awaiting = Some(FollowUp::Interview);
                return Some("An interview can bring up a lot of feelings. Would you like a tip for preparing?".into());
            }
        }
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
        // "whats my name" too: without it the introduction was skipped and
        // only memory was read ("I am Joey!" then "Whats my name" did not know).
        if matches!(lower, "what is my name" | "what's my name" | "whats my name" | "who am i") {
            if let Some(name) = &self.introduction {
                return Some(format!("You're {name}."));
            }
        }
        let (intro, follow_up) = raw
            .split_once(". ")
            .or_else(|| {
                raw.split_once(" and I ")
                    .map(|(a, _)| (a, &raw[a.len() + 5..]))
            })
            .unwrap_or((raw, ""));
        let intro = intro.trim_end_matches(['.', '!']).trim();
        if let Some(name) = ["I'm ", "I’m ", "I am ", "You can call me "]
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
                let rest = super::normalize(follow_up);
                if !raw.contains('?') {
                    if let Some(item) = super::after(&rest, &["i like ", "i enjoy ", "i love "])
                        .filter(|s| super::social::activity(s))
                    {
                        self.introduction = Some(name.into());
                        let question = self.remember_interest(item, None);
                        return Some(if question.contains(&format!(", {name}?")) {
                            question
                        } else {
                            format!("Nice to meet you, {name}. {question}")
                        });
                    }
                }
                // Kept before the follow-up is read: an unrecognised one
                // ("I'm Joey and I like chess.") returns None below so another
                // route can answer it, and the name was lost with it.
                self.introduction = Some(name.into());
                let extra = if follow_up.is_empty() {
                    String::new()
                } else if matches!(
                    super::normalize(follow_up).as_str(),
                    "how are you" | "how are you doing"
                ) {
                    " I'm doing well, thanks. How are you?".into()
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
                return Some(format!("Nice to meet you, {name}.{extra}"));
            }
        }
        if matches!(lower, "what about you" | "how about you" | "and you") {
            return Some(if let Some(Interest { item, .. }) = self.interests.last() {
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
        if let Some(FollowUp::Interest(index)) = awaiting {
            let Interest { item, reason } = self.interests.get_mut(index)?;
            if !raw.contains('?')
                && [
                    "they are ",
                    "they're ",
                    "it is ",
                    "it's ",
                    "it gives ",
                    "it helps ",
                    "it lets ",
                    "it gets ",
                    "it makes ",
                    "they make ",
                    "they give ",
                    "they help ",
                ]
                .iter()
                .any(|prefix| lower.starts_with(prefix))
            {
                let lower = swap_person(lower);
                *reason = Some(lower.clone());
                return Some(format!("So you like {item} because {lower}."));
            }
        }
        if let Some(reason) = lower.strip_prefix("because ") {
            let why = swap_person(reason);
            return Some(match awaiting {
                Some(FollowUp::Interest(index)) => {
                    let interest = self.interests.get_mut(index)?;
                    interest.reason = Some(why.clone());
                    format!(
                        "So you like {} because {why}. What else do you enjoy?",
                        interest.item
                    )
                }
                Some(FollowUp::Mood(subject)) => {
                    format!("So you're {subject} because {why}. How did that come about?")
                }
                _ => "What does that explain?".into(),
            });
        }
        if matches!(
            lower,
            "what do i like" | "what do i enjoy" | "what did i say i like"
        ) {
            let mut items: Vec<_> = self.interests.iter().map(|i| i.item.as_str()).collect();
            return Some(match items.pop() {
                None => "I don't know yet. What do you enjoy?".into(),
                Some(last) if items.is_empty() => format!("You said you like {last}."),
                Some(last) => format!("You said you like {} and {last}.", items.join(", ")),
            });
        }
        if let Some(item) = super::after(
            lower,
            &["why do i like ", "why do i enjoy ", "why do i love "],
        ) {
            let Some(index) = self.index(item) else {
                return Some("I don't know yet. What do you enjoy about it?".into());
            };
            let interest = self.interests.remove(index);
            self.interests.push(interest);
            let interest = self.interests.last()?;
            if let Some(reason) = &interest.reason {
                return Some(format!("You said it's because {reason}."));
            }
            self.awaiting = Some(FollowUp::Interest(self.interests.len() - 1));
            return Some(format!(
                "You haven't told me why yet. What do you like about {}?",
                interest.item
            ));
        }
        if matches!(lower, "what do you like" | "what do you enjoy" | "is there anything you like"
            | "is there anything you enjoy" | "what things do you like")
        {
            return Some("I don't have personal preferences. What do you enjoy?".into());
        }
        if let Some(item) = asked_taste(lower) {
            return Some(if self.index(item).is_some() {
                format!("I don't have personal preferences. You mentioned that you like {item}.")
            } else {
                format!("I don't have personal preferences. What do you think of {item}?")
            });
        }
        let statement = lower.strip_prefix("actually, ").unwrap_or(lower);
        if !raw.contains('?') {
            // Validate the entire correction before removing any old interest.
            let correction = statement
                .strip_prefix("i meant ")
                .and_then(|s| s.split_once(", not ").map(|(new, old)| (old, new)))
                .or_else(|| {
                    let change = super::after(
                        statement,
                        &["i don't like ", "i no longer enjoy ", "i don't enjoy "],
                    )?;
                    let (old, new) = change.split_once(" but ")?;
                    let old = old.trim_end_matches(',');
                    Some((
                        old.strip_suffix(" anymore").unwrap_or(old),
                        super::after(new, &["i like ", "i enjoy ", "i love "])?,
                    ))
                });
            if let Some((old, new)) = correction {
                let index = self.index(old)?;
                if new.is_empty()
                    || new.len() > 120
                    || new
                        .split_whitespace()
                        .any(|w| matches!(w, "not" | "if" | "unless" | "but" | "or" | "and"))
                {
                    return None;
                }
                let previous = self.interests.remove(index).item;
                let follow = self.remember_interest(new, None);
                return Some(format!("I'll replace {previous} with {new}. {follow}"));
            }
            if let Some(item) = [
                "i don't like ",
                "i no longer like ",
                "i no longer enjoy ",
                "i dislike ",
                "i do not enjoy ",
                "i'm not fond of ",
                "i don't enjoy ",
                "i do not like ",
            ]
            .iter()
            .find_map(|prefix| statement.strip_prefix(prefix))
            {
                let item = item.strip_suffix(" anymore").unwrap_or(item);
                // "I don't like it when it rains" dislikes a SITUATION, and
                // "What would you prefer instead of it when it rains?" was
                // the reply.
                if item.is_empty()
                    || item.len() > 120
                    || item
                        .split_whitespace()
                        .any(|w| matches!(w, "but" | "if" | "unless" | "when" | "because" | "whenever"))
                {
                    return None;
                }
                if let Some(index) = self.index(item) {
                    let previous = self.interests.remove(index).item;
                    return Some(format!(
                        "Okay, I'll stop saying you like {previous}. What do you enjoy now?"
                    ));
                }
                if statement.ends_with(" anymore") || statement.starts_with("i no longer ") {
                    return Some(format!(
                        "You no longer enjoy {item}. What do you enjoy now?"
                    ));
                }
                if !matches!(item, "it" | "that") {
                    return Some(super::social::alternative(item));
                }
            }
        }
        let lower = if raw.contains('?') { lower } else { statement };
        if !raw.contains('?') {
            if let Some(item) = lower
                .strip_suffix(" is my favorite pastime")
                .or_else(|| lower.strip_suffix(" is something i love"))
                .or_else(|| lower.strip_suffix(" is something i enjoy"))
                .or_else(|| lower.strip_prefix("i spend my free time "))
                .or_else(|| lower.strip_prefix("in my spare time i enjoy "))
                .or_else(|| lower.strip_suffix(" is my favourite pastime"))
                .filter(|s| super::social::activity(s))
            {
                return Some(self.remember_interest(item, None));
            }
        }
        if let Some(item) = super::after(
            lower,
            &[
                "i like ",
                "i'm into ",
                "i am into ",
                "i enjoy ",
                "i love ",
                "i also like ",
                "i also enjoy ",
                "i also love ",
                "i really like ",
                "i really enjoy ",
                "i really love ",
                "i adore ",
                "i'm fond of ",
                "i am fond of ",
                "i'm a big fan of ",
            ],
        ) {
            if item.is_empty() || item.len() > 120 {
                return None;
            }
            let (item, reason) = item
                .split_once(" because ")
                .map_or((item, None), |(i, r)| (i, Some(swap_person(r))));
            if matches!(item, "it" | "that") || item == "you" || item.starts_with("you ") {
                return None;
            }
            if raw.contains('?') {
                return None;
            }
            return Some(self.remember_interest(without_when(item), reason));
        }
        if let Some(mood) = lower
            .strip_prefix("i am ")
            .or_else(|| lower.strip_prefix("i'm "))
        {
            if matches!(
                mood.strip_prefix("feeling ")
                    .unwrap_or(mood)
                    .trim_start_matches("a little ")
                    .split_whitespace()
                    .next(),
                Some("happy" | "excited" | "sad" | "worried" | "tired" | "nervous" | "proud")
            ) {
                self.awaiting = Some(FollowUp::Mood(mood.to_owned()));
                return Some(format!("Why are you {mood}?"));
            }
        }
        None
    }
    fn remember_interest(&mut self, item: &str, reason: Option<String>) -> String {
        let previous = self
            .index(item)
            .and_then(|i| self.interests.remove(i).reason);
        if self.interests.len() >= 16 {
            self.interests.remove(0);
        }
        self.interests.push(Interest {
            item: item.into(),
            reason: reason.or(previous),
        });
        if self.interests.last().is_some_and(|i| i.reason.is_some()) {
            return format!("What else do you enjoy besides {item}?");
        }
        self.awaiting = Some(FollowUp::Interest(self.interests.len() - 1));
        super::social::interest(item, self.introduction.as_deref())
    }
}

/// A question about Lexi's own tastes, and what it is about: "do you like
/// music", "is there any kind of music you like", "what kind of music do you
/// like". Only "do you like X" was read; the others drew "I don't know
/// either way." or no reply at all. Favourites have their own reply.
pub(crate) fn asked_taste(lower: &str) -> Option<&str> {
    const LIKE: &[&str] = &["like", "enjoy", "love", "prefer", "listen to", "play", "read", "watch", "eat"];
    const KIND: &[&str] = &["kind of ", "kinds of ", "type of ", "types of ", "sort of ", "sorts of ", "genre of "];
    if let Some(rest) = ["do you like ", "do you enjoy ", "do you love "].iter().find_map(|p| lower.strip_prefix(p)) {
        return taste_item(rest);
    }
    // "what kind of music do you like", "is there any kind of music you like"
    for (lead, mid) in [("what ", " do you "), ("is there any ", " you "), ("is there ", " you "), ("are there any ", " you ")] {
        let Some(rest) = lower.strip_prefix(lead) else { continue };
        let rest = KIND.iter().find_map(|k| rest.strip_prefix(k)).unwrap_or(rest);
        let Some((thing, verb)) = rest.split_once(mid) else { continue };
        if lead == "what " && !KIND.iter().any(|k| lower[5..].starts_with(k)) {
            continue; // "what do you like" has no item; "what music do you like" is read below
        }
        if LIKE.contains(&verb.trim()) {
            return taste_item(thing);
        }
    }
    // "what music do you like"
    let rest = lower.strip_prefix("what ")?;
    let (thing, verb) = rest.split_once(" do you ")?;
    (LIKE.contains(&verb.trim()) && !thing.contains(' ')).then(|| taste_item(thing)).flatten()
}

/// What a taste is about: a few plain words, not a clause ("to read", "it
/// when I visit" are not things).
fn taste_item(s: &str) -> Option<&str> {
    let s = s.trim();
    let first = s.split_whitespace().next()?;
    let ok = s.split_whitespace().count() <= 4
        && !matches!(first, "to" | "it" | "that" | "this" | "them" | "me" | "him" | "her" | "when" | "how" | "what"
            | "anything" | "something" | "someone" | "anyone" | "somebody" | "anybody")
        && s.chars().all(|c| c.is_alphabetic() || c == ' ' || c == '-' || c == '\'');
    ok.then_some(s)
}
