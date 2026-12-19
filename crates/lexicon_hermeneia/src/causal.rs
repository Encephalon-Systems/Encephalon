//! Explicit causes shared by choice verification and open-ended reading.
use super::{Proposition, proposition};
use lexicon_grammaticae::{Lexicon, WordType, roles::verb_lemma, utils::split_sentences};

// At the end of a short clause the tagger can read a past-tense verb
// as an adjective. Only repair an unmodified, attested final verb.
pub(super) fn event(lex: &Lexicon, text: &str) -> Proposition {
    let mut p = proposition(lex, text);
    if let [_, last] = p.terms.as_mut_slice() {
        if text.split_whitespace().last() == Some(last.as_str())
            && lex.has_type(last, &WordType::VerbPast)
        {
            *last = verb_lemma(lex, last, &WordType::VerbPast);
        }
    }
    p
}

pub(super) struct Link<'a> {
    pub id: usize,
    pub effect: Proposition,
    pub cause: Proposition,
    text: &'a str,
}

pub(super) fn links<'a>(lex: &Lexicon, lines: &'a [String]) -> Vec<Link<'a>> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(id, line)| {
            let raw = line.trim().trim_end_matches(['.', '!']);
            let lower = raw.to_ascii_lowercase();
            // Only handle a single unambiguous connector per sentence.
            if lower.split_whitespace().filter(|w| *w == "because").count()
                + lower.matches(", so ").count()
                != 1
            {
                return None;
            }
            if raw.ends_with('?')
                || lower.split_whitespace().any(|w| {
                    matches!(
                        w,
                        "if" | "unless"
                            | "might"
                            | "could"
                            | "would"
                            | "maybe"
                            | "perhaps"
                            | "possibly"
                    )
                })
            {
                return None;
            }
            let (effect, cause) = if lower.starts_with("because ") {
                let (why, what) = raw[8..].split_once(", ")?;
                (what, why)
            } else if let Some(i) = lower.find(" because ") {
                (&raw[..i], &raw[i + 9..])
            } else {
                let i = lower.find(", so ")?;
                (&raw[i + 5..], &raw[..i])
            };
            let text = cause.trim().trim_end_matches(',');
            // "Because of the rain, …" as well as "… because of the rain".
            let text = if lower.starts_with("because of ") || lower.contains(" because of ") {
                text.get(3..)?
            } else {
                text
            };
            if text.is_empty() || effect.trim().is_empty() {
                return None;
            }
            Some(Link {
                id,
                effect: event(lex, &effect.to_lowercase()),
                cause: event(lex, &text.to_lowercase()),
                text,
            })
        })
        .collect()
}

fn same(a: &Proposition, b: &Proposition) -> bool {
    a.terms.len() >= 2 && a.negative == b.negative && a.terms == b.terms
}

fn unique<'a>(edges: &'a [Link<'a>], event: &Proposition) -> Option<&'a Link<'a>> {
    let mut matches = edges.iter().filter(|e| same(&e.effect, event));
    let first = matches.next()?;
    if same(&first.cause, event) || matches.any(|e| !same(&e.cause, &first.cause)) {
        return None;
    }
    Some(first)
}

/// Match a whole event, then optionally follow one further explicit link.
/// Preserve the source's wording and point of view inside quotations.
pub fn explain_cause(lex: &Lexicon, source: &str, q: &str) -> Option<(String, String)> {
    let q = super::strip_lead_in(q);
    let event = q
        .strip_prefix("why did ")
        .or_else(|| q.strip_prefix("why does "))?;
    if source.len() > 16384 || event.len() > 512 {
        return None;
    }
    let lines = split_sentences(source);
    if lines.len() > 256 {
        return None;
    }
    let edges = links(lex, &lines);
    let target = proposition(lex, event);
    let direct = unique(&edges, &target)?;
    if target.negative
        || edges
            .iter()
            .any(|e| e.effect.negative && e.effect.terms == target.terms)
    {
        return None;
    }
    let mut answer = format!("The stated reason was “{}”.", direct.text);
    let mut proof = format!("Sentence {}: {}", direct.id + 1, lines[direct.id]);
    if let Some(earlier) = unique(&edges, &direct.cause) {
        if same(&earlier.cause, &target) {
            return None;
        }
        answer.push_str(&format!(" The passage traces that to “{}”.", earlier.text));
        proof = format!("Sentence {}: {} {proof}", earlier.id + 1, lines[earlier.id]);
    }
    Some((answer, proof))
}
