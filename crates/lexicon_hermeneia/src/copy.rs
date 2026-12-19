//! Point to a named subject in a short passage. Never decode a name from logits.
use super::{discourse, evidence_for, proposition};
use lexicon_grammaticae::{Lexicon, WordType, utils::split_sentences};

fn name(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
        && word
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '-' | '’' | '\''))
        && !matches!(
            word.to_ascii_lowercase().as_str(),
            "a" | "an"
                | "the"
                | "he"
                | "she"
                | "it"
                | "they"
                | "we"
                | "you"
                | "i"
                | "who"
                | "someone"
                | "nobody"
                | "everyone"
                | "no"
                | "nothing"
                | "this"
                | "that"
                | "which"
                | "what"
                | "somebody"
                | "one"
        )
}

/// None leaves other readers in control. A recognized but unsupported
/// question gets an explicit abstention, so decoding cannot invent a name.
pub fn copy_subject(
    lex: &Lexicon,
    passage: &str,
    question: &str,
    rank: impl Fn(&str, &str, &str) -> f32,
) -> Option<(String, String)> {
    let q = question.trim().trim_end_matches('?').to_lowercase();
    let predicate = q.strip_prefix("who ")?;
    let words: Vec<_> = predicate.split_whitespace().collect();
    if !(2..=5).contains(&words.len())
        || passage.len() > 16384
        || ![WordType::VerbPast, WordType::VerbSg]
            .iter()
            .any(|tag| lex.has_type(words[0], tag))
        || words.iter().any(|w| {
            matches!(
                *w,
                "not"
                    | "never"
                    | "did"
                    | "does"
                    | "was"
                    | "is"
                    | "that"
                    | "which"
                    | "and"
                    | "or"
                    | "because"
                    | "before"
                    | "after"
            )
        })
    {
        return None;
    }
    let lines = split_sentences(passage);
    if lines.is_empty() || lines.len() > 32 {
        return None;
    }
    let mut names = Vec::new();
    let mut same_action = false;
    for line in &lines {
        if line.ends_with('?') {
            return None;
        }
        let mut parts = line.trim_end_matches(['.', '!']).split_whitespace();
        let actor = parts.next()?;
        let action = parts.next()?;
        if !name(actor)
            || ![WordType::VerbPast, WordType::VerbSg]
                .iter()
                .any(|tag| lex.has_type(&action.to_lowercase(), tag))
            || parts
                .clone()
                .any(|w| matches!(w, "and" | "or" | "but" | "because" | "if" | "that"))
        {
            return None;
        }
        same_action |= action.eq_ignore_ascii_case(words[0]);
        if !names.contains(&actor) {
            names.push(actor);
        }
    }
    if !same_action {
        return None;
    }
    let graph = discourse(lex, &lines);
    let mut chosen = None;
    for actor in names {
        let claim = proposition(lex, &format!("{actor} {predicate}"));
        let evidence = evidence_for(lex, &graph, &claim);
        if evidence.support.is_empty() {
            continue;
        }
        if !evidence.against.is_empty() {
            return Some((
                "I found conflicting evidence.".into(),
                format!("The passage both supports and contradicts the claim about {actor}."),
            ));
        }
        if chosen.is_some() {
            return Some((
                "More than one person matches.".into(),
                "Multiple subjects have supporting sentences.".into(),
            ));
        }
        // Only rank witnesses for the same actor. Scores cannot break a tie between people.
        let i = evidence
            .support
            .into_iter()
            .filter(|&i| lines[i].split_whitespace().next() == Some(actor))
            .max_by(|&a, &b| rank(&q, actor, &lines[a]).total_cmp(&rank(&q, actor, &lines[b])))?;
        chosen = Some((
            actor.to_owned(),
            format!("Sentence {}: {}", i + 1, lines[i]),
        ));
    }
    Some(chosen.unwrap_or_else(|| {
        (
            "I couldn't verify who did that.".into(),
            "No named subject has matching evidence in this passage.".into(),
        )
    }))
}
