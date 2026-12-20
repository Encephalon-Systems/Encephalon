//! Match complete options against symbolic answers. Never learn option text.
use super::{Context, Validator, knowledge, normalize, reading};

fn parse(raw: &str) -> Option<(&str, Vec<&str>)> {
    let (stem, rest) = raw.split_once(" (A) ")?;
    if stem.trim().is_empty() || raw.len() > 4096 {
        return None;
    }
    let mut choices = Vec::new();
    let mut start = 0;
    for (i, _) in rest.match_indices(" (") {
        let suffix = &rest.as_bytes()[i..];
        if suffix.len() < 5 || suffix[3..5] != *b") " {
            continue;
        }
        if choices.len() >= 7 || suffix[2] != b'B' + choices.len() as u8 {
            return None;
        }
        choices.push(rest[start..i].trim());
        start = i + 5;
    }
    choices.push(rest[start..].trim());
    (choices.len() >= 2 && choices.iter().all(|s| !s.is_empty())).then_some((stem, choices))
}

fn bare(s: &str) -> &str {
    ["the ", "a ", "an "]
        .iter()
        .find_map(|a| s.strip_prefix(a))
        .unwrap_or(s)
}

pub(super) fn solve(
    ctx: &mut Context,
    raw: &str,
    v: &Validator,
    mind: &super::Mind,
) -> Option<(String, String)> {
    let (stem, choices) = parse(raw)?;
    let q = normalize(stem);
    let mut matches = Vec::new();
    let mut topic = None;
    let mut reason = String::new();
    let mut count_unit = None;
    let inverse = [
        ("which tool is used for ", "everyday_use"),
        ("which item is used for ", "everyday_use"),
        ("which of these is used for ", "everyday_use"),
        ("which instrument measures ", "measures"),
        ("which of these measures ", "measures"),
        ("which material is ", "material_property"),
        ("which of these is ", "noun_kind"),
        ("which one is ", "noun_kind"),
        ("which country has the capital ", "capital_city"),
    ]
    .iter()
    .find_map(|(prefix, pred)| q.strip_prefix(prefix).map(|value| (*pred, bare(value))));
    if let Some(process) = super::practical::selection(&q) {
        for choice in &choices {
            let option = normalize(choice);
            let noun = bare(&option);
            if let Some(proof) = super::practical::support(noun, process) {
                matches.push(*choice);
                reason = proof;
                topic = Some(noun.to_owned());
            }
        }
    } else if let Some((pred, value)) = inverse {
        for choice in &choices {
            let option = normalize(choice);
            let noun = bare(&option);
            if pred == "noun_kind" {
                let verdict = mind.reasoner().is_a(noun, value);
                if verdict.is_yes() {
                    matches.push(*choice);
                    topic = Some(noun.to_owned());
                    reason = verdict.explain();
                    continue;
                }
            }
            if noun.len() <= 64
                && noun.bytes().all(|c| c.is_ascii_lowercase() || c == b' ')
                && knowledge::properties(pred, noun)
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(value))
            {
                matches.push(*choice);
                topic = Some(noun.to_owned());
                reason = format!("Lexicon Enkyklios lists {value} for {noun} ({pred}/2).");
            }
        }
    } else {
        let values = if let Some((items, evidence)) = super::practical::tools(&q) {
            reason = evidence;
            if let [item] = items.as_slice() {
                topic = Some(item.clone());
            }
            items
        } else if let Some((text, question)) = stem.rsplit_once(". ") {
            // A self-contained problem must not borrow evidence from an earlier passage.
            let answer = reading::grouped_count(v, &q)
                .inspect(|_| {
                    count_unit = q
                        .rsplit_once(". how many ")
                        .and_then(|(_, tail)| tail.split_whitespace().next());
                })
                .or_else(|| {
                    let query = normalize(question);
                    if reading::count_question(text, &query) {
                        return None;
                    }
                    reading::Passage::parse(text, v)?.answer(v, question, &query)
                });
            if let Some((answer, proof)) = answer {
                reason = proof;
                vec![answer]
            } else {
                Vec::new()
            }
        } else if let Some((answer, evidence)) = ctx.document_choice(v, &q) {
            reason = evidence;
            vec![answer]
        } else if let Some(fact) = knowledge::lookup(ctx, &q) {
            reason = format!(
                "Lexicon Enkyklios lists {} for {} ({}).",
                fact.values.join(", "),
                fact.noun,
                fact.label.to_lowercase()
            );
            topic = Some(fact.noun);
            fact.values
        } else if let Some(answer) = super::math::try_math(&q) {
            reason = format!("I calculated {answer}.");
            vec![
                answer
                    .rsplit_once(" = ")
                    .map_or(answer.as_str(), |(_, value)| value)
                    .to_owned(),
            ]
        } else {
            Vec::new()
        };
        for &choice in &choices {
            let canonical = |s: &str| {
                let normalized = normalize(s);
                let text = bare(&normalized);
                if let Some(unit) = count_unit {
                    if let Some((n, u)) = text.split_once(' ') {
                        if n.parse::<u64>().is_ok()
                            && v.lexicon.singular_of(u) == v.lexicon.singular_of(unit)
                        {
                            return n.to_owned();
                        }
                    }
                }
                text.to_owned()
            };
            if values.iter().any(|s| canonical(s) == canonical(choice)) {
                matches.push(choice);
            }
        }
    }
    // Exact symbolic answers have priority. A self-contained stem must
    // never borrow a previous passage when its own evidence is insufficient.
    if matches.is_empty() && inverse.is_none() {
        // A reading instruction refers to the active document. A quotation
        // or a new fact before the question still supplies its own context.
        let inline = stem.rsplit_once(". ").filter(|(prefix, _)| {
            let lower = prefix.to_lowercase();
            ![
                "reread paragraph ",
                "reread paragraphs ",
                "read paragraph ",
                "read paragraphs ",
            ]
            .iter()
            .any(|intro| {
                lower.strip_prefix(intro).is_some_and(|refs| {
                    refs.split_whitespace().all(|w| {
                        matches!(w, "and" | "to" | "through")
                            || w.chars()
                                .all(|c| c.is_ascii_digit() || matches!(c, ',' | '-' | '–'))
                    })
                })
            })
        });
        let source = inline
            .map(|(s, _)| s)
            .or_else(|| ctx.passage.as_ref().map(|p| p.source.as_str()));
        if let Some(source) = source {
            let text = super::reading::explicit_passage(source).unwrap_or(source);
            let query = inline.map(|(_, q)| normalize(q)).unwrap_or(q);
            let report =
                lexicon_hermeneia::read_ranked(v.lexicon, text, &query, &choices, |_q, _c, _s| {
                    #[cfg(feature = "lingua")]
                    if let Some(model) = crate::lingua::model() {
                        return model.relevance(_q, _c, _s);
                    }
                    0.0
                });
            if let Some(report) = &report {
                ctx.confidence = Some(report.confidence);
                reason = format!("{} {}", report.explanation, report.confidence.explain());
                if let Some(index) = report.selected {
                    matches.push(choices[index]);
                }
            }
            // A test question left blank is wrong for certain. When no rule
            // proves a choice, guess from the passage's wording, and say so.
            // A number is computed or not at all: wording says nothing of it.
            let numeric = choices.iter().all(|c| c.trim().trim_end_matches('.').replace([',', '$', '%'], "").parse::<f64>().is_ok());
            // A passage that contradicts itself, or proves two choices
            // equally, is a finding a guess would only hide.
            use lexicon_logos::evidence::Basis;
            let found = report.as_ref().is_some_and(|r| matches!(r.confidence, Basis::Conflict | Basis::Ambiguous));
            if matches.is_empty() && !numeric && !found {
                // The whole stem is the question: a box or a definition before
                // the question names what to look for. Its prefix is not the
                // passage when one is active; search both together.
                let question = stem;
                let joined;
                let text = match (inline, ctx.passage.as_ref()) {
                    (Some((prefix, _)), Some(p)) => {
                        let full = super::reading::explicit_passage(&p.source).unwrap_or(&p.source);
                        joined = format!("{prefix}. {full}");
                        joined.as_str()
                    }
                    _ => text,
                };
                let negative = lexicon_hermeneia::guess::negative(question);
                // Evidence that already narrowed the field limits the guess.
                let narrowed: Vec<usize> = report
                    .as_ref()
                    .map(|r| {
                        (0..choices.len())
                            .filter(|&i| {
                                let e = &r.evidence[i];
                                if negative { !e.against.is_empty() } else { !e.support.is_empty() && e.against.is_empty() }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let candidates: Vec<usize> =
                    if narrowed.is_empty() { (0..choices.len()).collect() } else { narrowed };
                // Think first: rule out what the passage contradicts or never
                // mentions, and guess only among what is left.
                if let Some(lexicon_hermeneia::guess::Thought { index, why, by_elimination }) =
                    lexicon_hermeneia::guess::think(text, question, &choices, &candidates)
                {
                    let basis = if by_elimination { Basis::Elimination } else { Basis::Guess };
                    ctx.confidence = Some(basis);
                    // What the rules found stays in the explanation.
                    let found = report.as_ref().map_or(String::new(), |r| format!("{} ", r.explanation));
                    reason = format!("{found}{why} {}", basis.explain());
                    matches.push(choices[index]);
                }
            }
        }
    }
    Some(match matches.as_slice() {
        [choice] => {
            if let Some(noun) = topic {
                ctx.set_topic(&noun);
            }
            (choice.to_string(), reason)
        }
        [] => (
            "I couldn't verify any of those choices.".into(),
            if reason.is_empty() {
                "I lack a matching fact or calculation.".into()
            } else {
                reason
            },
        ),
        _ => (
            "More than one choice fits.".into(),
            format!("These options match: {}.", matches.join(", ")),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_must_be_ordered_and_complete() {
        assert!(parse("Pick one (A) red (C) blue").is_none());
        assert!(parse("Pick one (A) red (B) ").is_none());
        assert!(parse("Pick one (A) red").is_none());
        assert!(parse("Pick one (A) red (B) blue (B) black").is_none());
        let (_, choices) = parse("Pick one (A) Côte d’Ivoire (B) New Zealand").unwrap();
        assert_eq!(choices, ["Côte d’Ivoire", "New Zealand"]);
    }
}
