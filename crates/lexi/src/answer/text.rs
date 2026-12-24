// answer/text.rs - String helpers shared across the answer engine: peeling
// recognised question frames off an input and extracting the topic.

use super::dictionary::Relation;

/// Polite/embedding wrappers that front an embedded question and can be peeled
/// before a frame matcher is retried ("can you tell me what a dog is").
const EMBED_WRAPPERS: &[&str] = &[
    // "Give me a synonym for big." — a request for one, which the frames
    // below already answer without the "give me".
    "can you give me",
    "could you give me",
    "please give me",
    "give me",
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
    // A bare polite request wrapping a command verb: "can you define courage",
    // "could you look up helium". Without these, a perfectly ordinary polite
    // question was refused outright. Listed AFTER the longer "can you tell me"
    // forms, since `strip_prefix_any` returns the first match.
    //
    // Safe against faculty questions ("can you think", "can you reason") only
    // because `conversation::respond` answers those before any of this runs —
    // if that ordering ever changes, these will start peeling them into
    // dictionary lookups.
    "can you",
    "could you",
    "would you",
    "will you",
    "please",
];

/// Run `matcher` on `lower`, then on the input with up to three stacked embedding
/// wrappers peeled off, returning the first match.
fn with_wrapper_peeling<T>(lower: &str, matcher: impl Fn(&str) -> Option<T>) -> Option<T> {
    if let Some(t) = matcher(lower) {
        return Some(t);
    }
    let mut peeled = lower;
    for _ in 0..3 {
        let next = strip_prefix_any(peeled, &EMBED_WRAPPERS);
        if next.len() == peeled.len() {
            break;
        }
        peeled = next;
        if let Some(t) = matcher(peeled) {
            return Some(t);
        }
    }
    None
}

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
    // Bare framing first ("tell me about the sunset" -> "sunset"); otherwise peel
    // embedding wrappers and retry ("tell me what a dog is" -> ... -> "dog").
    with_wrapper_peeling(lower, extract_topic)
}

/// Strip a recognised synonym/antonym question frame and return the relation
/// being asked for and the target word, or None when `lower` isn't such a query.
pub fn thesaurus_query(lower: &str) -> Option<(Relation, String)> {
    with_wrapper_peeling(lower, match_relation_frame)
}

/// Match a synonym/antonym frame on `lower` (no wrapper peeling). Frames are
/// ordered longest-first so a leading article is consumed with the frame.
fn match_relation_frame(lower: &str) -> Option<(Relation, String)> {
    use Relation::*;
    // A SLICE, not a fixed-size array: the length was a hand-maintained number
    // that every addition had to update, which is exactly the kind of friction
    // that leaves a table half-filled — the antonym side had its "what is the
    // ... of" question forms and the synonym side did not, so "a synonym for
    // happy" answered while "what is a synonym for happy?" fell through to the
    // definitional route and returned nothing.
    const FRAMES: &[(&str, Relation)] = &[
        // Antonyms.
        ("what is the antonym of", Antonym),
        ("what is the antonym for", Antonym),
        ("what's the antonym of", Antonym),
        ("what is an antonym of", Antonym),
        ("what is an antonym for", Antonym),
        ("what's an antonym of", Antonym),
        ("what's an antonym for", Antonym),
        ("what are the antonyms of", Antonym),
        ("what are the antonyms for", Antonym),
        ("what are antonyms of", Antonym),
        ("what are antonyms for", Antonym),
        ("what is the opposite of", Antonym),
        ("what's the opposite of", Antonym),
        ("whats the opposite of", Antonym),
        ("the opposite of", Antonym),
        ("opposite of", Antonym),
        ("antonyms for", Antonym),
        ("antonyms of", Antonym),
        ("an antonym for", Antonym),
        ("an antonym of", Antonym),
        ("antonym for", Antonym),
        ("antonym of", Antonym),
        // Synonyms.
        ("what is another word for", Synonym),
        ("what's another word for", Synonym),
        ("whats another word for", Synonym),
        ("what is a synonym of", Synonym),
        ("what is a synonym for", Synonym),
        ("what's a synonym of", Synonym),
        ("what's a synonym for", Synonym),
        ("whats a synonym for", Synonym),
        ("what is the synonym of", Synonym),
        ("what is the synonym for", Synonym),
        ("what are the synonyms of", Synonym),
        ("what are the synonyms for", Synonym),
        ("what are synonyms of", Synonym),
        ("what are synonyms for", Synonym),
        ("what are other words for", Synonym),
        ("another word for", Synonym),
        ("other words for", Synonym),
        ("synonyms for", Synonym),
        ("synonyms of", Synonym),
        ("a synonym for", Synonym),
        ("a synonym of", Synonym),
        ("synonym for", Synonym),
        ("synonym of", Synonym),
        ("words like", Synonym),
    ];
    for (frame, rel) in FRAMES {
        if let Some(rest) = strip_word_prefix(lower, frame) {
            if let Some(target) = clean_target(rest) {
                return Some((*rel, target));
            }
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
    // "what is the meaning of" must precede "what is the", which left
    // "meaning of X" and answered "I don't know that one" (found exporting
    // the dictionary to Eternity).
    const FRAMES: [&str; 33] = [
        // Reached only when memory holds nothing about it (recall.rs).
        "tell me what you know about",
        "what do you know about",
        "what is the definition of",
        "what's the definition of",
        "what is the meaning of",
        "what's the meaning of",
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
        "look up the",
        "look up a",
        "look up",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_synonym_frames() {
        for q in [
            "synonyms for happy",
            "synonyms of happy",
            "a synonym for happy",
            "synonym of happy",
            "another word for happy",
            "what is another word for happy",
            "other words for happy",
            "words like happy",
            "can you tell me a synonym for happy",
        ] {
            assert_eq!(
                thesaurus_query(q),
                Some((Relation::Synonym, "happy".to_string())),
                "query: {q:?}"
            );
        }
    }

    #[test]
    fn recognizes_antonym_frames() {
        for q in [
            "antonyms for bold",
            "antonym of bold",
            "an antonym for bold",
            "opposite of bold",
            "the opposite of bold",
            "what is the opposite of bold",
            "what is the antonym of bold",
        ] {
            assert_eq!(
                thesaurus_query(q),
                Some((Relation::Antonym, "bold".to_string())),
                "query: {q:?}"
            );
        }
    }

    #[test]
    fn drops_leading_article_in_target() {
        assert_eq!(
            thesaurus_query("the opposite of the truth"),
            Some((Relation::Antonym, "truth".to_string()))
        );
    }

    #[test]
    fn non_thesaurus_queries_are_ignored() {
        assert_eq!(thesaurus_query("what is a dog"), None);
        assert_eq!(thesaurus_query("how are you"), None);
        // A definitional frame must not be mistaken for a thesaurus one.
        assert_eq!(query_target("what is a dog"), Some("dog".to_string()));
    }
}
