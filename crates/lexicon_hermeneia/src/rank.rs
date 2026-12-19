//! Bounded fallback for inference and summary questions. Direct proofs win.
use super::{Evidence, Lexicon, Proposition, equivalent, proposition};
use lexicon_disciplina::extract::{distributed, paragraph_ids};
use lexicon_logos::{evidence::ranked_choice, implications::Implications};
use lexicon_semantica::passage::paraphrase_points;

#[derive(Default)]
struct Candidate {
    points: u8,
    ids: Vec<usize>,
    reason: &'static str,
}

fn clean(line: &str) -> &str {
    line.split_once(' ')
        .filter(|(n, _)| n.trim_end_matches('.').parse::<u8>().is_ok())
        .map_or(line, |(_, rest)| rest)
}

fn rule(
    lex: &Lexicon,
    lines: &[String],
    blocks: &[(usize, usize)],
    choice: &str,
    target: &Proposition,
    e: &mut Evidence,
) -> Candidate {
    let [subject, verb, object] = target.terms.as_slice() else {
        return Candidate::default();
    };
    if verb != "be" || target.negative {
        return Candidate::default();
    }
    let surface = choice
        .trim_end_matches('.')
        .split_whitespace()
        .last()
        .unwrap_or("")
        .to_lowercase();
    let mut best = Candidate::default();
    for doc in 0..=blocks.last().map_or(0, |b| b.0) {
        let mut implications = Implications::default();
        let mut members = Vec::new();
        let mut excluded = Vec::new();
        let mut inclusions = Vec::new();
        let mut forbidden = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if blocks[i].0 != doc || line.ends_with('?') {
                continue;
            }
            let text = clean(line).trim_end_matches('.').to_lowercase();
            let words: Vec<_> = text.split_whitespace().collect();
            match words.as_slice() {
                [name, "is", "a" | "an", class] if *name == subject => {
                    members.push((class.to_string(), i))
                }
                [name, "is", "not", "a" | "an", class] if *name == subject => {
                    excluded.push(class.to_string())
                }
                [quantifier, kind, "are", property] if matches!(*quantifier, "all" | "no") => {
                    let kind = lex.singular_of(kind);
                    let prop = lex.singular_of(property);
                    if prop == *object || *property == object || *property == surface {
                        implications.conclude(&kind, *quantifier == "all", i);
                    }
                    if *quantifier == "no" {
                        forbidden.push((kind, prop));
                    } else if prop != *property {
                        inclusions.push((kind, prop, i));
                    }
                }
                _ => {}
            }
        }
        for (kind, prop, id) in inclusions {
            if !excluded.contains(&prop) && !forbidden.iter().any(|(k, p)| k == &kind && p == &prop)
            {
                implications.include(&kind, prop, id);
            }
        }
        let result = implications.infer(
            members
                .iter()
                .filter(|(kind, _)| !excluded.contains(kind))
                .map(|(kind, i)| (kind.as_str(), *i)),
        );
        if let Some(ids) = result.opposition {
            e.against.extend(ids);
        }
        if let Some(ids) = result.support {
            best = Candidate {
                points: 9,
                ids,
                reason: "A stated membership and a universal rule imply the conclusion.",
            };
        }
    }
    best
}

fn summary(lex: &Lexicon, lines: &[String], blocks: &[(usize, usize)], choice: &str) -> Candidate {
    let lower = choice.trim_end_matches('.').to_lowercase();
    let body = lower.strip_prefix("the ").unwrap_or(&lower);
    let Some((topic, description)) = body.split_once(' ') else {
        return Candidate::default();
    };
    let (description, detail) = description
        .split_once(" as ")
        .map_or((description, None), |(a, b)| (a, Some(b)));
    if !matches!(
        description,
        "changed over time"
            | "changes over time"
            | "went through many stages"
            | "grew in stages"
            | "developed in stages"
            | "goes through several stages"
            | "changed in stages"
    ) {
        return Candidate::default();
    }
    let mut witnesses = Vec::new();
    let mut timed = Vec::new();
    let mut states = std::collections::BTreeSet::new();
    for (id, line) in lines.iter().enumerate() {
        let text = clean(line).to_lowercase();
        let words: Vec<_> = text
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .collect();
        if line.ends_with('?')
            || words.iter().any(|w| {
                matches!(
                    *w,
                    "never" | "not" | "unchanged" | "might" | "if" | "always"
                )
            })
        {
            continue;
        }
        let Some(at) = words.iter().position(|w| *w == topic) else {
            continue;
        };
        let tail = &words[at + 1..];
        let state = match tail {
            ["was" | "were" | "became" | "turned" | "began", state, ..] => *state,
            [
                v @ ("grew" | "changed" | "developed" | "expanded" | "shrank"),
                ..,
            ] => *v,
            _ => continue,
        };
        let time = words.iter().any(|w| {
            matches!(
                *w,
                "years"
                    | "months"
                    | "days"
                    | "weeks"
                    | "later"
                    | "eventually"
                    | "finally"
                    | "then"
                    | "first"
                    | "next"
                    | "now"
            )
        });
        if time {
            timed.push(id);
        }
        if states.insert((blocks[id].0, state.to_string())) {
            witnesses.push(id);
        }
    }
    // Prefer time-stamped states, while checking for competing documents
    // before narrowing the witnesses.
    let mut ids = distributed(lines, blocks, &witnesses);
    if ids.is_empty() {
        return Candidate::default();
    }
    let doc = blocks[ids[0]].0;
    let dated: Vec<_> = witnesses
        .iter()
        .copied()
        .filter(|i| timed.contains(i) && blocks[*i].0 == doc)
        .collect();
    let strongest = distributed(lines, blocks, &dated);
    if !strongest.is_empty() {
        ids = strongest;
    }
    let markers = timed.iter().filter(|i| ids.contains(i)).count();
    if markers < 2 {
        return Candidate::default();
    }
    if let Some(detail) = detail {
        let claim = proposition(lex, detail);
        if claim.negative || claim.terms.len() < 2 {
            return Candidate::default();
        }
        let Some(id) = lines.iter().enumerate().position(|(i, line)| {
            blocks[i].0 == doc
                && !line.ends_with('?')
                && clean(line)
                    .trim_end_matches('.')
                    .eq_ignore_ascii_case(detail)
        }) else {
            return Candidate::default();
        };
        ids.push(id);
    }
    Candidate {
        points: 6 + markers as u8,
        ids,
        reason: "Three paragraphs describe the topic at different times, suggesting a process of change.",
    }
}

pub fn choose(
    lex: &Lexicon,
    lines: &[String],
    q: &str,
    choices: &[&str],
    evidence: &mut [Evidence],
) -> Option<(usize, String)> {
    let main = matches!(
        q,
        "what is the main idea of the passage"
            | "what is the main idea"
            | "which sentence best summarizes the passage"
    );
    let inference = q
        .split_whitespace()
        .any(|w| matches!(w, "infer" | "inferred" | "conclude" | "conclusion"))
        || q.contains("best supported")
        || q.contains("most likely true");
    if (!main && !inference)
        || q.contains(" not ")
        || q.contains("false")
        || q.contains("except")
        || evidence.iter().any(|e| !e.support.is_empty())
    {
        return None;
    }
    let blocks = paragraph_ids(lines);
    let facts: Vec<_> = lines
        .iter()
        .filter(|_| !main)
        .map(|s| proposition(lex, clean(s)))
        .collect();
    let mut options = Vec::new();
    for (choice, e) in choices.iter().zip(evidence.iter_mut()) {
        if main {
            options.push(summary(lex, lines, &blocks, choice));
            continue;
        }
        let target = proposition(lex, &choice.to_lowercase());
        if let Some((_, focus)) = q.rsplit_once(" about ") {
            if !target
                .terms
                .first()
                .is_some_and(|word| focus.split_whitespace().any(|w| w == word))
            {
                options.push(Candidate::default());
                continue;
            }
        }
        let mut candidate = rule(lex, lines, &blocks, choice, &target, e);
        for (id, fact) in facts.iter().enumerate() {
            if lines[id].ends_with('?') {
                continue;
            }
            let points =
                paraphrase_points(&target.terms, &fact.terms, |a, b| equivalent(lex, a, b));
            if points == 0 {
                continue;
            }
            if target.negative != fact.negative {
                e.against.push(id);
            } else if points > candidate.points {
                candidate = Candidate {
                    points,
                    ids: vec![id],
                    reason: "The subject and ordered details match after checking word meanings.",
                };
            }
        }
        options.push(candidate);
    }
    let scores: Vec<_> = options.iter().map(|c| c.points).collect();
    // Rank before recording new witnesses. Preserve both sides even on a
    // tie, so follow-ups distinguish ambiguity from missing evidence.
    let ranked = ranked_choice(&scores, evidence);
    for (candidate, item) in options.iter().zip(evidence.iter_mut()) {
        item.support.extend(&candidate.ids);
    }
    // An ordinary inference question can have multiple valid conclusions.
    // Only comparative questions ask us to choose between supported claims.
    if !q.contains("best")
        && !q.contains("most likely")
        && options
            .iter()
            .zip(evidence.iter())
            .filter(|(c, e)| c.points >= 8 && e.against.is_empty())
            .count()
            > 1
    {
        return None;
    }
    let winner = ranked?;
    // For a best-answer comparison require agreement from the learned
    // preference head. It cannot promote an eliminated or unproven option.
    let strength = |c: &Candidate| {
        super::preference([
            u8::from(c.points == 10),
            if c.ids.len() > 1 {
                c.ids.len().min(3) as u8
            } else {
                0
            },
            0,
            u8::from(c.points > 0 && c.points < 10 && c.ids.len() == 1),
        ])
    };
    if options.iter().enumerate().any(|(i, c)| {
        i != winner && evidence[i].against.is_empty() && strength(c) >= strength(&options[winner])
    }) {
        return None;
    }
    let mut explanation = options[winner].reason.to_string();
    for (i, c) in options.iter().enumerate() {
        let label = (b'A' + i as u8) as char;
        if evidence[i].against.is_empty() {
            explanation.push_str(&format!(" {label} scored {}/10.", c.points));
        } else {
            explanation.push_str(&format!(" {label} was eliminated by counterevidence."));
        }
    }
    for &i in &options[winner].ids {
        if blocks[i].1 > 0 {
            explanation.push_str(&format!(
                " Paragraph {} backs sentence {}.",
                blocks[i].1,
                i + 1
            ));
        }
    }
    Some((winner, explanation))
}
