// answer/text.rs - String helpers shared across the answer engine: peeling
// recognised question frames off an input and extracting the topic.

/// If `s` begins with any of `prefixes` on a word boundary, return the trimmed
/// remainder; otherwise return `s` unchanged. Used to strip a leading command
/// word (e.g. "calculate 2 + 2" -> "2 + 2").
pub fn strip_prefix_any<'a>(s: &'a str, prefixes: &[&str]) -> &'a str {
    for p in prefixes {
        if let Some(rest) = strip_word_prefix(s, p) {
            return rest;
        }
    }
    s
}

/// `str::strip_prefix` that only matches on a word boundary, so the frame "what"
/// never strips a prefix of "whatsoever". Returns the trimmed remainder.
pub fn strip_word_prefix<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = s.strip_prefix(prefix)?;
    if rest.is_empty() {
        Some(rest)
    } else if rest.starts_with(' ') {
        Some(rest.trim_start())
    } else {
        None
    }
}

/// Trim, drop a single leading article, and reject the empty string.
pub fn clean_target(s: &str) -> Option<String> {
    let mut t = s.trim();
    for art in ["a ", "an ", "the "] {
        if let Some(rest) = t.strip_prefix(art) {
            t = rest.trim();
            break;
        }
    }
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

/// Strip a recognised factual/definitional question frame and return the topic
/// being asked about, or None when `lower` isn't framed as such a question.
pub fn query_target(lower: &str) -> Option<String> {
    // Try the bare framing first ("tell me about the sunset" -> "sunset").
    if let Some(t) = extract_topic(lower) {
        return Some(t);
    }

    // Otherwise peel a polite/embedding wrapper that fronts an *embedded*
    // question and retry ("tell me what a dog is" -> "what a dog is" -> "dog").
    // Repeat to handle stacked wrappers ("can you please tell me what ...").
    let mut peeled = lower;
    for _ in 0..3 {
        let next = strip_prefix_any(
            peeled,
            &[
                "can you please tell me",
                "could you please tell me",
                "can you tell me",
                "could you tell me",
                "please tell me",
                "i want to know",
                "i would like to know",
                "i'd like to know",
                "do you know",
                "tell me",
                "please",
            ],
        );
        if next.len() == peeled.len() {
            break;
        }
        peeled = next;
        if let Some(t) = extract_topic(peeled) {
            return Some(t);
        }
    }
    None
}

/// Match a definitional/factual frame on `lower` (no wrapper peeling) and return
/// the topic, or None.
fn extract_topic(lower: &str) -> Option<String> {
    // "what does X mean" / "what do X mean" / "what did X mean"
    for lead in ["what does ", "what do ", "what did "] {
        if let Some(rest) = lower.strip_prefix(lead) {
            if let Some(x) = rest
                .strip_suffix(" mean")
                .or_else(|| rest.strip_suffix(" means"))
            {
                return clean_target(x);
            }
        }
    }

    // Trailing-copula form: "what a dog is", "what the moon is", "what dog is".
    // Only fires when the clause actually ends in the copula, so "what is a dog"
    // (handled by a leading frame below) is untouched.
    if let Some(rest) = strip_word_prefix(lower, "what") {
        if let Some(mid) = rest.strip_suffix(" is").or_else(|| rest.strip_suffix(" are")) {
            if let Some(target) = clean_target(mid) {
                return Some(target);
            }
        }
    }

    // Frames ordered longest-first so the article is consumed with the frame.
    const FRAMES: [&str; 26] = [
        "what is the definition of",
        "what's the definition of",
        "definition of",
        "what is a",
        "what is an",
        "what is the",
        "what is",
        "what's a",
        "what's an",
        "what's the",
        "what's",
        "whats a",
        "whats an",
        "whats the",
        "whats",
        "what are the",
        "what are",
        "who is the",
        "who is",
        "who was",
        "tell me about",
        "describe",
        "define",
        "meaning of",
        "what was a",
        "what was",
    ];
    for frame in FRAMES {
        if let Some(rest) = strip_word_prefix(lower, frame) {
            return clean_target(rest);
        }
    }
    None
}
