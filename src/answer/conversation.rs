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
        "yes" | "yeah" | "yep" | "yup" | "sure" | "ok" | "okay" => {
            return Some("Got it.".into())
        }
        "no" | "nope" | "nah" => return Some("All right.".into()),
        "sorry" | "my apologies" | "apologies" => return Some("No worries.".into()),
        _ => {}
    }

    // Greetings.
    if starts_any(
        lower,
        &[
            "hello", "hi", "hey", "hiya", "howdy", "yo", "greetings",
            "good morning", "good afternoon", "good evening",
        ],
    ) {
        return Some("Hello! I'm Lexi. Ask me something, or give me a sentence to check.".into());
    }

    // Well-being check.
    if contains_any(
        lower,
        &["how are you", "how's it going", "hows it going", "how are things", "how do you do"],
    ) {
        return Some("Running well — every pattern loaded and ready. What can I do for you?".into());
    }

    // "I'm fine / I'm good" responses to our own question.
    if contains_any(lower, &["i am fine", "i'm fine", "i am good", "i'm good", "i am well", "i'm well"]) {
        return Some("Glad to hear it!".into());
    }

    // Identity.
    if contains_any(
        lower,
        &[
            "who are you", "what are you", "what is your name", "what's your name",
            "your name", "tell me about yourself",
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
    // about \"chicken\""). They deserve a straight answer, and the honest one is
    // no: this engine has no model, no inference and no learning.
    if let Some(faculty) = self_faculty_query(lower) {
        return Some(format!(
            "No — I don't {faculty}. I'm rule-based: I match sentences against \
             hand-written grammar patterns and look words up in a fixed dictionary. \
             There's no model behind me and I don't learn between turns. What I can \
             do is check a sentence's grammar, define a word, give synonyms, do \
             arithmetic, and look up particles and elements."
        ));
    }

    // Capabilities / help.
    if contains_any(
        lower,
        &[
            "what can you do", "what do you do", "how can you help", "what can i ask",
            "can you help", "what are you capable of",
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
    if contains_any(lower, &["thank you", "thanks", "thank u", "thx", "appreciate it", "cheers"]) {
        return Some("You're welcome!".into());
    }

    // Farewell.
    if starts_any(lower, &["bye", "goodbye", "good night", "goodnight", "farewell", "see you", "see ya", "later"]) {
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
    const WHY_VERBS: [&str; 9] =
        ["feel", "like", "love", "hate", "enjoy", "want", "need", "prefer", "miss"];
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
fn swap_person(s: &str) -> String {
    s.split_whitespace()
        .map(|w| match w {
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
    needles.iter().any(|n| s == *n || s.starts_with(&format!("{} ", n)))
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
        "do you have the ability to", "do you have the capacity to",
        "are you able to", "are you capable of", "do you know how to",
        "can you actually", "can you really", "are you conscious",
        "are you sentient", "are you alive", "are you intelligent",
        "do you", "can you", "could you",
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
            assert!(self_faculty_query(q).is_none(), "{q:?} misread as a faculty question");
        }
    }

    #[test]
    fn capability_and_identity_questions_still_route_correctly() {
        assert!(respond("what can you do").is_some_and(|r| r.contains("Try:")));
        assert!(respond("who are you").is_some_and(|r| r.contains("I'm Lexi")));
    }
}
