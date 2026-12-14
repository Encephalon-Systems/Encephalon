//! Prefer a unique local clue. Only a bare lookup can borrow clues from
//! the preceding turn, and competing readings always require clarification.
use super::{Context, Validator, clarify::Choice};
use crate::concepts::{ConceptGraph, senses::readings};
use crate::reasoning::Reasoner;
use lexicon_grammaticae::{Lexicon, WordType};

pub(super) static BASE: once_cell::sync::Lazy<ConceptGraph> =
    once_cell::sync::Lazy::new(ConceptGraph::new);

pub(super) fn cues(sentence: &str) -> Vec<String> {
    sentence
        .replace("n’t", " not")
        .replace("n't", " not")
        .split(|c: char| !c.is_alphabetic() && c != '-')
        .filter(|w| (w.len() >= 3 || *w == "no") && w.len() <= 48)
        .take(48)
        .map(str::to_owned)
        .collect()
}

fn negated(tokens: &[String]) -> bool {
    tokens
        .iter()
        .any(|t| matches!(t.as_str(), "no" | "not" | "never" | "without" | "instead"))
}

// A clue is useful only if it distinguishes readings. Search hints are
// lexical associations, not assertions added to the graph.
fn infer(word: &str, tokens: &[String], graph: &ConceptGraph) -> Option<(&'static str, String)> {
    if tokens.is_empty() || negated(tokens) {
        return None;
    }
    let r = Reasoner::new(graph);
    let mut best = None;
    for sense in readings(word) {
        let properties = r.properties(sense.node);
        let parts = r.parts(sense.node);
        let ancestors = graph.ancestors(sense.node);
        let clue = tokens.iter().find(|w| {
            let token = w.as_str();
            if token == word {
                return false;
            }
            let matches = |value: &str| token == value || token.strip_suffix('s') == Some(value);
            matches(sense.label)
                || sense.hints.split_whitespace().any(matches)
                || parts.iter().any(|p| matches(p))
                || properties.iter().any(|p| matches(&p.property))
                || ancestors
                    .iter()
                    .any(|a| matches(a) && !matches!(a.as_str(), "object" | "thing" | "entity"))
        });
        if let Some(clue) = clue {
            if best.is_some() {
                return None;
            }
            best = Some((sense.label, clue.clone()));
        }
    }
    best
}

fn choose(
    ctx: &mut Context,
    lex: &Lexicon,
    word: &str,
    label: &str,
    why: String,
) -> Option<String> {
    let choice = Choice::lookup(lex, word, false)?;
    ctx.ask_meaning(word.into(), choice);
    let answer = ctx.select_meaning(label)?;
    ctx.explanation = Some(why);
    Some(answer)
}

pub(super) fn lookup(
    ctx: &mut Context,
    lex: &Lexicon,
    graph: Option<&ConceptGraph>,
    target: &str,
) -> Option<String> {
    if target.contains(" and ") || target.contains(" or ") {
        return None;
    }
    let word = target
        .split_once(" in ")
        .map(|(head, _)| head)
        .unwrap_or(target)
        .split_whitespace()
        .last()?;
    if readings(word).next().is_none() {
        return None;
    }
    let previous = word == target;
    let local = cues(target);
    let tokens = if previous { &ctx.previous } else { &local };
    let Some((label, clue)) = infer(word, tokens, graph.unwrap_or_else(|| &BASE)) else {
        let choice = Choice::lookup(lex, word, false)?;
        return Some(ctx.ask_meaning(word.into(), choice));
    };
    let source = if previous {
        "your previous turn"
    } else {
        "your question"
    };
    choose(
        ctx,
        lex,
        word,
        label,
        format!("The word “{clue}” in {source} suggests the {label} meaning of “{word}”."),
    )
}

// A speaker can explicitly frame a sentence as a question of permission,
// skill or possibility. Give that framing a vote, never a silent override.
fn modal_hint(
    tokens: &[String],
    local: Option<(&'static str, &'static str)>,
) -> Option<(&'static str, &'static str)> {
    if negated(tokens) {
        return local;
    }
    let mut hint = local;
    for token in tokens {
        let label = match token.as_str() {
            "allowed" | "permission" | "permitted" => "permission",
            "ability" | "skill" | "capability" => "ability",
            "possible" | "possibility" => "possibility",
            _ => continue,
        };
        if hint.is_some_and(|(h, _)| h != label) {
            return None;
        }
        hint.get_or_insert((label, "your previous turn mentioned this interpretation"));
    }
    hint
}

fn modal(words: &[String], i: usize) -> Option<(&'static str, &'static str)> {
    let before = i.checked_sub(1).map(|j| words[j].as_str()).unwrap_or("");
    let after = words.get(i + 1).map(String::as_str).unwrap_or("");
    if matches!(after, "happen" | "occur") || matches!(before, "sometimes" | "occasionally") {
        Some(("possibility", "the sentence describes a possible event"))
    } else if (i == 0
        && matches!(after, "i" | "we")
        && matches!(
            words.get(2).map(String::as_str),
            Some("leave" | "borrow" | "use" | "go" | "enter")
        ))
        || (before == "you"
            && matches!(after, "leave" | "go" | "enter")
            && words.last().is_some_and(|w| w == "now"))
    {
        Some((
            "permission",
            "the wording suggests asking for or granting permission",
        ))
    } else if matches!(before, "i" | "he" | "she" | "we" | "they" | "birds")
        && matches!(
            after,
            "swim" | "read" | "write" | "fly" | "speak" | "sing" | "dance"
        )
    {
        Some(("ability", "the sentence describes a skill or capacity"))
    } else {
        None
    }
}

pub(super) fn example(
    ctx: &mut Context,
    lex: &Lexicon,
    graph: Option<&ConceptGraph>,
    validator: &Validator,
    lower: &str,
) -> Option<String> {
    let (head, sentence) = lower.strip_prefix("what does ")?.split_once(" mean in ")?;
    let trim = ['"', '“', '”', '‘', '’', '\''];
    let word = head.trim_matches(trim);
    let sentence = sentence.trim_matches(trim);
    let choice = Choice::lookup(lex, word, false)?;
    let details = validator.validate(sentence);
    let hits: Vec<_> = details
        .words
        .iter()
        .enumerate()
        .filter(|(_, w)| *w == word)
        .map(|(i, _)| i)
        .collect();
    if hits.is_empty() {
        return Some(format!("I couldn't find “{word}” in that example."));
    }
    if word != "can" {
        let graph = graph.unwrap_or_else(|| &BASE);
        let clauses = details.clauses(lex);
        let mut interpretations = Vec::new();
        for &position in &hits {
            let reading = scoped_reading(&details, &clauses, position, graph);
            if hits.len() == 1 {
                if let Some((label, reason)) = reading {
                    return choose(ctx, lex, word, label, reason);
                }
                return Some(ctx.ask_meaning(word.into(), choice));
            }
            let description = reading
                .map(|(label, reason)| format!("{label}. {reason}"))
                .unwrap_or_else(|| "unclear from this clause".into());
            interpretations.push(format!("{}. {description}", interpretations.len() + 1));
        }
        ctx.set_topic(word);
        return Some(interpretations.join("\n"));
    }
    let mut roles = Vec::new();
    for &i in &hits {
        let (role, label, basis) = match details.tags[i] {
            WordType::Auxiliary => {
                let local = modal(&details.words, i);
                let reading = if hits.len() == 1 {
                    modal_hint(&ctx.previous, local)
                } else {
                    local
                };
                match reading {
                    Some((label, basis)) => ("modal auxiliary", Some(label), basis),
                    None => (
                        "modal auxiliary",
                        None,
                        "ability, permission or possibility",
                    ),
                }
            }
            WordType::NounSg => ("noun", Some("container"), "a container"),
            WordType::VerbBase | WordType::VerbPl => {
                ("verb", Some("preservation"), "to preserve food")
            }
            _ => ("unclear", None, "more context needed"),
        };
        if hits.len() == 1 {
            if let Some(label) = label {
                let why = match details.tags[i] {
                    WordType::NounSg => "“Can” occupies a noun position in the sentence.".into(),
                    WordType::VerbBase | WordType::VerbPl => {
                        "“Can” is the main verb here, so I read it as preserving food.".into()
                    }
                    _ => format!("I inferred {label} because {basis}."),
                };
                let answer = choose(ctx, lex, word, label, why)?;
                return Some(format!("Most likely a {role}. {answer}"));
            }
            ctx.ask_meaning(word.into(), choice);
            return Some(format!("I read “can” as a {role}. Did you mean {basis}?"));
        }
        let detail = if role == "modal auxiliary" {
            label.unwrap_or(basis)
        } else {
            basis
        };
        roles.push(format!("{}. {role} ({detail})", roles.len() + 1));
    }
    ctx.set_topic(word);
    Some(roles.join("\n"))
}

/// Restrict evidence to the named occurrence. A nearby participant's
/// properties are not evidence about the target.
fn scoped_reading(
    details: &lexicon_grammaticae::ValidationDetails,
    clauses: &[lexicon_grammaticae::roles::Clause],
    position: usize,
    graph: &ConceptGraph,
) -> Option<(&'static str, String)> {
    let words = &details.words;
    let word = &words[position];
    if negated(words) {
        return None;
    }
    for clause in clauses {
        let Some(arg) = clause.arguments().find(|a| a.head == position) else {
            continue;
        };
        let modifiers: Vec<_> = arg.modifiers.iter().map(|&i| words[i].clone()).collect();
        if !modifiers.is_empty() {
            if let Some((label, clue)) = infer(word, &modifiers, graph) {
                return Some((
                    label,
                    format!("“{clue}” modifies “{word}”, which suggests the {label} meaning."),
                ));
            }
        }
        // A predicate describes its subject. Only possession and copular
        // clauses also license borrowing the complement as a description.
        if clause.subject.head != position {
            return None;
        }
        let evidence = match clause.lemma.as_str() {
            "be" => clause.complement?,
            "have" | "own" => clause.object.as_ref()?.head,
            "make" if clause.passive => {
                clause
                    .obliques
                    .iter()
                    .find(|(_, a)| a.role == lexicon_grammaticae::roles::Role::Material)?
                    .1
                    .head
            }
            _ if !clause.passive => clause.predicate,
            _ => return None,
        };
        let (label, clue) = infer(word, &words[evidence..=evidence], graph)?;
        return Some((
            label,
            format!("“{clue}” describes “{word}” in this clause, suggesting the {label} meaning."),
        ));
    }
    // A short fragment such as “river bank” can lack a predicate.
    if clauses.is_empty() && words.len() <= 3 {
        let (label, clue) = infer(word, words, graph)?;
        return Some((
            label,
            format!("“{clue}” suggests the {label} meaning of “{word}”."),
        ));
    }
    None
}

/// Explicit analysis requests are read-only even when the example contains
/// a teachable statement.
pub(super) fn analyze(validator: &Validator, lower: &str) -> Option<String> {
    let example = lower
        .strip_prefix("analyze ")
        .or_else(|| lower.strip_prefix("analyse "))?
        .trim_matches(['"', '“', '”', '‘', '’', '\'']);
    let d = validator.validate(example);
    let mut lines = Vec::new();
    for c in d.clauses(validator.lexicon) {
        let mut parts = Vec::new();
        let describe = |label: &str, a: &lexicon_grammaticae::roles::Argument| {
            let mut text = format!("{label} “{}” ({:?})", d.words[a.head], a.role);
            for &m in &a.modifiers {
                text.push_str(&format!(", modified by “{}”", d.words[m]));
            }
            text
        };
        parts.push(describe("Subject", &c.subject));
        let voice = if c.passive { ", passive" } else { "" };
        parts.push(format!(
            "predicate “{}” ({}{})",
            d.words[c.predicate], c.lemma, voice
        ));
        if let Some(a) = &c.object {
            parts.push(describe("object", a));
        }
        if let Some(a) = &c.indirect_object {
            parts.push(describe("indirect object", a));
        }
        if let Some(a) = &c.by_agent {
            parts.push(describe("by-phrase", a));
        }
        for (i, a) in &c.obliques {
            parts.push(describe(&format!("{}-phrase", d.words[*i]), a));
        }
        if let Some(i) = c.complement {
            parts.push(format!("complement “{}”", d.words[i]));
        }
        lines.push(format!("{}.", parts.join(" · ")));
    }
    Some(if lines.is_empty() {
        "I couldn't identify a clear subject and predicate.".into()
    } else {
        lines.join("\n")
    })
}
