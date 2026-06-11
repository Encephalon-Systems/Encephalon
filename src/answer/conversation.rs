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
