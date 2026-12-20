//! Compare each proposed answer to passage evidence without storing the options.
mod causal;
pub use causal::explain_cause;
mod copy;
mod literary;
mod parallel;
mod rank;
mod vocabulary;
pub use copy::copy_subject;
mod context;
pub mod guess;
pub mod markup;
pub use context::interpret;
use lexicon_grammaticae::{
    Lexicon,
    paraphrase::{equivalent, terms},
    utils::split_sentences,
};
use lexicon_logos::evidence::{Evidence, select};
use lexicon_semantica::passage::{Discourse, Proposition};

pub struct Reading {
    pub selected: Option<usize>,
    pub confidence: lexicon_logos::evidence::Basis,
    pub evidence: Vec<Evidence>,
    pub explanation: String,
}

fn proposition(lex: &Lexicon, text: &str) -> Proposition {
    let (terms, negative) = terms(lex, text);
    Proposition {
        terms,
        negative,
        antecedent: None,
        links: vec![],
    }
}

fn discourse(lex: &Lexicon, lines: &[String]) -> Discourse {
    let mut graph = Discourse::default();
    let mut referent: Option<(String, usize)> = None;
    for (i, line) in lines.iter().enumerate() {
        let mut p = proposition(lex, line);
        let names: Vec<_> = line
            .split_whitespace()
            .filter(|w| {
                w.starts_with(char::is_uppercase)
                    && !matches!(*w, "The" | "A" | "An" | "He" | "She" | "It" | "They")
            })
            .collect();
        let single = !p.terms.iter().any(|t| t == "and");
        if let Some(first) = p.terms.first_mut() {
            if matches!(first.as_str(), "she" | "he") && names.is_empty() {
                if let Some((name, index)) = referent.take() {
                    let gender = lexicon_grammaticae::lexicon::gender::gender_of(&name);
                    use lexicon_grammaticae::lexicon::gender::Gender;
                    if matches!(
                        (first.as_str(), gender),
                        ("she", Some(Gender::Female)) | ("he", Some(Gender::Male))
                    ) {
                        *first = name.clone();
                        p.antecedent = Some(index);
                        referent = Some((name, index));
                    }
                }
            } else {
                referent = match names.as_slice() {
                    [name] if name.eq_ignore_ascii_case(first) && single => {
                        Some((first.clone(), i))
                    }
                    _ => None,
                };
            }
        }
        graph.push(p);
    }
    graph
}

// One lexical substitution needs two stable anchors. Never substitute
// the subject, or reverse the order of the participants.
fn aligned(lex: &Lexicon, a: &[String], b: &[String]) -> bool {
    if a.is_empty() || a.len() != b.len() || a[0] != b[0] {
        return false;
    }
    let mut changes = a.iter().zip(b).filter(|(x, y)| x != y);
    match changes.next() {
        None => true,
        Some((x, y)) => a.len() >= 3 && changes.next().is_none() && equivalent(lex, x, y),
    }
}

fn evidence_for(lex: &Lexicon, graph: &Discourse, claim: &Proposition) -> Evidence {
    let mut result = Evidence::default();
    for (i, line) in graph.sentences.iter().enumerate() {
        let size = claim.terms.len();
        let witnesses = aligned(lex, &claim.terms, &line.terms)
            || (size >= 3
                && !claim.negative
                && !line.negative
                && line.terms.get(size).is_some_and(|w| {
                    matches!(
                        w.as_str(),
                        "because" | "during" | "after" | "before" | "while"
                    )
                })
                && aligned(lex, &claim.terms, &line.terms[..size]));
        if !witnesses {
            // A positive adjective can rule out its direct opposite for
            // the same subject. "Not hot" alone does not establish "cold".
            if !claim.negative
                && !line.negative
                && size == 3
                && line.terms.len() == 3
                && claim.terms[1] == "be"
                && claim.terms[..2] == line.terms[..2]
                && lex.antonyms(&line.terms[2]).contains(&claim.terms[2])
                && [&line.terms[2], &claim.terms[2]]
                    .iter()
                    .all(|w| lex.has_type(w, &lexicon_grammaticae::WordType::Adjective))
            {
                result.against.extend(line.antecedent);
                result.against.push(i);
            }
            continue;
        }
        let ids = if line.negative == claim.negative {
            &mut result.support
        } else {
            &mut result.against
        };
        ids.extend(line.antecedent);
        ids.push(i);
    }
    result
}

/// Bind the shared head in "Who carried the box that contained the tools?".
/// Require both predicates and an actual mention link. No support from a
/// matching noun alone or from the wrong actor.
fn relative(lex: &Lexicon, graph: &Discourse, choice: &str, left: &str, right: &str) -> Evidence {
    let first = proposition(lex, &format!("{choice} {left}"));
    let mut evidence = Evidence::default();
    let Some(head) = first.terms.last() else {
        return evidence;
    };
    let second = proposition(lex, &format!("{head} {right}"));
    if first.terms.len() < 3 || second.terms.len() < 2 {
        return evidence;
    }
    for (j, clause) in graph.sentences.iter().enumerate() {
        if !aligned(lex, &clause.terms, &second.terms) || clause.negative != second.negative {
            continue;
        }
        for &i in &clause.links {
            let actor = &graph.sentences[i];
            if aligned(lex, &actor.terms, &first.terms) {
                let ids = if actor.negative == first.negative {
                    &mut evidence.support
                } else {
                    &mut evidence.against
                };
                ids.extend(actor.antecedent);
                ids.extend([i, j]);
            }
        }
    }
    evidence
}

// Match the effect and the reason separately. A reason from an unrelated
// sentence cannot be attached to the event in the question.
fn reason(lex: &Lexicon, lines: &[String], question: &str, answer: &str) -> Evidence {
    let mut result = Evidence::default();
    let effect = proposition(lex, question);
    let normalized = answer.trim_end_matches('.').to_lowercase();
    let cause = causal::event(
        lex,
        normalized.strip_prefix("because ").unwrap_or(&normalized),
    );
    let links = causal::links(lex, lines);
    for causal::Link {
        id,
        effect: observed,
        cause: stated,
        ..
    } in &links
    {
        if effect.negative != observed.negative || !aligned(lex, &effect.terms, &observed.terms) {
            continue;
        }
        if aligned(lex, &cause.terms, &stated.terms) {
            if cause.negative == stated.negative {
                result.support.push(*id);
            } else {
                result.against.push(*id);
            }
            continue;
        }
        // Require a complete shared event, matching polarity and distinct
        // witnesses. Never join on just a participant or a loose synonym.
        if stated.terms.len() < 2 || cause.terms == effect.terms || stated.terms == effect.terms {
            continue;
        }
        for causal::Link {
            id: other,
            effect: bridge,
            cause: origin,
            ..
        } in &links
        {
            if id != other
                && stated.terms == bridge.terms
                && stated.negative == bridge.negative
                && origin.terms == cause.terms
                && origin.negative == cause.negative
                && origin.terms != bridge.terms
            {
                result.support.extend([*other, *id]);
            }
        }
    }
    result.support.sort_unstable();
    result.support.dedup();
    result
}

// Show related evidence on abstention. Mere lexical overlap cannot make
// an option true, especially when both participants occur in reverse order.
fn related(
    lex: &Lexicon,
    graph: &Discourse,
    question: &str,
    option: &str,
    rank: &dyn Fn(usize) -> f32,
) -> Option<usize> {
    let content = |s: &str| {
        terms(lex, s)
            .0
            .into_iter()
            .filter(|w| {
                w.len() > 2
                    && !matches!(
                        w.as_str(),
                        "have"
                            | "they"
                            | "their"
                            | "that"
                            | "for"
                            | "from"
                            | "with"
                            | "she"
                            | "him"
                            | "her"
                            | "which"
                            | "what"
                            | "how"
                            | "why"
                            | "when"
                            | "this"
                            | "and"
                            | "but"
                            | "about"
                            | "paragraph"
                            | "passage"
                            | "story"
                            | "most"
                            | "likely"
                            | "author"
                            | "sentence"
                            | "can"
                            | "would"
                            | "could"
                    )
            })
            .collect::<std::collections::BTreeSet<_>>()
    };
    let prompt = content(question);
    let option = content(option);
    graph
        .sentences
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let mut a = 0;
            let mut b = 0;
            for w in p.terms.iter().collect::<std::collections::BTreeSet<_>>() {
                if prompt.contains(w) {
                    a += 1;
                } else if option.contains(w) {
                    b += 1;
                }
            }
            (a >= 1 && b >= 1).then_some(((a + b, b, std::cmp::Reverse(i)), i))
        })
        .max_by(|(a, i), (b, j)| rank(*i).total_cmp(&rank(*j)).then_with(|| a.cmp(b)))
        .map(|(_, i)| i)
}

/// Remove a lead-in such as "according to the passage, " from a lowercased
/// question. Every reader that matches question frames shares this list.
pub fn strip_lead_in(q: &str) -> &str {
    [
        "according to the passage, ",
        "based on the passage, ",
        "according to the story, ",
        "based on the story, ",
    ]
    .iter()
    .find_map(|p| q.strip_prefix(p))
    .unwrap_or(q)
}

fn interpretation(
    lex: &Lexicon,
    graph: &Discourse,
    lines: &[String],
    q: &str,
    choice: &str,
) -> Evidence {
    let q = strip_lead_in(q);
    if let Some(action) = q
        .strip_prefix("why did ")
        .or_else(|| q.strip_prefix("why does "))
    {
        return reason(lex, lines, action, choice);
    }
    if let Some(word) = vocabulary::target(q) {
        return Evidence {
            support: vocabulary::support(lex, lines, q, word, choice),
            against: vec![],
        };
    }
    let mut claim = proposition(lex, choice);
    if let Some((_, focus)) = q.split_once("statement about ") {
        let topic = terms(lex, focus).0;
        if !topic.iter().any(|w| claim.terms.contains(w)) {
            return Evidence::default();
        }
    }
    if let Some(predicate) = q.strip_prefix("who ") {
        if let Some((left, right)) = predicate
            .split_once(" that ")
            .or_else(|| predicate.split_once(" which "))
        {
            return relative(lex, graph, choice, left, right);
        }
        claim = proposition(lex, &format!("{choice} {predicate}"));
    } else if let Some(subject) = q.strip_prefix("what did ") {
        claim = proposition(lex, &format!("{subject} {choice}"));
    } else if let Some(subject) = q.strip_prefix("what does ") {
        claim = proposition(lex, &format!("{subject} {choice}"));
    } else if !q.contains("statement")
        && !q.contains("true")
        && !q.contains("false")
        && !q.contains("supported")
        && !q.contains("contradict")
        && !q.contains("according to")
    {
        return Evidence::default();
    }
    evidence_for(lex, graph, &claim)
}

pub fn read(lex: &Lexicon, source: &str, q: &str, choices: &[&str]) -> Option<Reading> {
    read_ranked(lex, source, q, choices, |_, _, _| 0.0)
}

pub fn read_ranked(
    lex: &Lexicon,
    source: &str,
    q: &str,
    choices: &[&str],
    rank: impl Fn(&str, &str, &str) -> f32,
) -> Option<Reading> {
    if source.len() > 16384
        || choices.len() < 2
        || choices.len() > 8
        || q.contains("except")
        || q.contains("not supported")
        || q.contains("least")
        || q.contains("not false")
        || q.contains("not contradicted")
    {
        return None;
    }
    let lines: Vec<_> = split_sentences(source)
        .into_iter()
        .map(|s| s.trim().to_owned())
        .collect();
    if lines.is_empty() || lines.len() > 256 {
        return None;
    }
    let graph = discourse(lex, &lines);
    let mut evidence: Vec<_> = choices
        .iter()
        .map(|choice| interpretation(lex, &graph, &lines, q, choice))
        .collect();

    let parallel = parallel::detect(lex, &lines, q);
    if let Some(pattern) = &parallel {
        for (item, choice) in evidence.iter_mut().zip(choices) {
            if pattern.supports(choice) {
                item.support.extend(&pattern.answer.ids);
            }
        }
    }
    let contextual = if parallel.is_none() {
        interpret(lex, source, q)
    } else {
        None
    };
    let mut inferred = vec![false; choices.len()];
    if let Some(answer) = &contextual {
        let expected = terms(lex, &answer.text);
        for (i, (item, option)) in evidence.iter_mut().zip(choices).enumerate() {
            let actual = terms(lex, option);
            if literary::matches_choice(q, &answer.text, option)
                || (literary::actor(q).is_none()
                    && expected.1 == actual.1
                    && aligned(lex, &expected.0, &actual.0))
            {
                inferred[i] = item.support.is_empty();
                item.support.extend(&answer.ids);
            }
        }
    }
    let seek_false = q.contains("false") || q.contains("contradict") || q.contains("not true");
    let direct = select(&evidence, seek_false);
    let ranked = if direct.is_none() && !seek_false {
        rank::choose(lex, &lines, q, choices, &mut evidence)
    } else {
        None
    };
    let selected = direct.or_else(|| ranked.as_ref().map(|(i, _)| *i));
    let mut explanation = contextual
        .map(|a| format!("{} ", a.reason))
        .unwrap_or_default();
    if let Some((_, why)) = &ranked {
        explanation.push_str(why);
        explanation.push(' ');
    }
    if let Some(pattern) = &parallel {
        explanation.push_str(&pattern.answer.reason);
        explanation.push(' ');
    }
    for (i, e) in evidence.iter().enumerate() {
        let mut ids: Vec<_> = e.support.iter().chain(&e.against).copied().collect();
        ids.sort_unstable();
        ids.dedup();
        explanation.push_str(&format!("{} is {}. ", (b'A' + i as u8) as char, e.status()));
        if ids.is_empty() {
            if let Some(id) = related(lex, &graph, q, choices[i], &|id| {
                rank(q, choices[i], &lines[id])
            }) {
                explanation.push_str(&format!(
                    "Related sentence {} is inconclusive. “{}” ",
                    id + 1,
                    lines[id]
                ));
            }
        }
        // Choose excerpts within an established interpretation only. Never
        // hide the opposing side of a conflict behind a relevance score.
        if ids.len() > 3 && (e.support.is_empty() || e.against.is_empty()) {
            ids.sort_by_cached_key(|&id| {
                std::cmp::Reverse((rank(q, choices[i], &lines[id]) * 10000.) as i64)
            });
            ids.truncate(3);
            ids.sort_unstable();
        } else if !e.support.is_empty() && !e.against.is_empty() {
            ids = vec![*e.support.last().unwrap(), *e.against.last().unwrap()];
            ids.sort_unstable();
        }
        for &id in ids.iter().take(3) {
            explanation.push_str(&format!("Sentence {} says “{}” ", id + 1, lines[id]));
        }
    }
    Some(Reading {
        confidence: if selected.is_some_and(|i| inferred[i])
            && (literary::actor(q).is_some()
                || q.contains("theme")
                || q.contains("lesson")
                || q.contains("the author compare ")
                || q.ends_with("message"))
        {
            lexicon_logos::evidence::Basis::Literary
        } else if ranked.is_some() {
            lexicon_logos::evidence::Basis::Ranked
        } else if parallel.is_some() && selected.is_some() {
            lexicon_logos::evidence::Basis::Parallel
        } else if selected.is_some_and(|i| !inferred[i]) && vocabulary::target(q).is_some() {
            lexicon_logos::evidence::Basis::Lexical
        } else if selected.is_some_and(|i| !inferred[i] && evidence[i].support.len() > 1)
            && (q.contains("why did ") || q.contains("why does "))
        {
            lexicon_logos::evidence::Basis::Causal
        } else {
            lexicon_logos::evidence::basis(
                &evidence,
                selected,
                selected.is_some_and(|i| inferred[i]),
                seek_false,
            )
        },
        selected,
        evidence,
        explanation: explanation.trim_end().to_owned(),
    })
}

/// Lingua's pairwise head scores direct evidence, corroborating observations,
/// counterevidence and paraphrase. The result is an ordering only.
fn preference(features: [u8; 4]) -> f32 {
    let weights: &[u8; 16] = include_bytes!("../../../experiments/hermeneia/answer_rank.bin");
    weights
        .chunks_exact(4)
        .zip(features)
        .map(|(bytes, n)| f32::from_le_bytes(bytes.try_into().unwrap()) * f32::from(n))
        .sum()
}
