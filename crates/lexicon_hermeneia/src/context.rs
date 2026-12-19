use super::*;
use lexicon_disciplina::extract::{main_idea, theme};

pub struct Answer {
    pub text: String,
    pub reason: String,
    pub ids: Vec<usize>,
}

pub fn interpret(lex: &Lexicon, source: &str, q: &str) -> Option<Answer> {
    if source.len() > 16384
        || !(q.starts_with("why did ")
            || q.starts_with("why does the author compare ")
            || literary::actor(q).is_some()
            || q.contains("paragraphs ")
            || q.contains("main idea")
            || q.contains("theme")
            || q.contains("lesson")
            || q.ends_with("message")
            || q.contains("mean")
            || q.starts_with("what was "))
    {
        return None;
    }
    let lines: Vec<_> = split_sentences(source)
        .into_iter()
        .map(|s| s.trim().to_owned())
        .collect();
    if lines.len() <= 256 {
        if q.contains("the author compare ") {
            return literary::comparison(lex, &lines, q);
        }
        if let Some(name) = literary::actor(q) {
            return literary::feeling(lex, &lines, name);
        }
    }
    if !(2..=256).contains(&lines.len()) {
        return None;
    }
    if let Some(pattern) = parallel::detect(lex, &lines, q) {
        return Some(pattern.answer);
    }
    let (text, ids, how) = match q {
        "what is the main idea"
        | "what is the main idea of the passage"
        | "which sentence states the main idea" => {
            let (text, ids) = main_idea(&lines)?;
            (
                text,
                ids,
                "The topic sentence connects these supporting details",
            )
        }
        "what is the theme"
        | "what is the theme of the story"
        | "what lesson does the story teach"
        | "which theme fits the story"
        | "which theme is best supported by the story"
        | "what lesson does the author want readers to learn"
        | "what is the author’s message"
        | "what is the author's message" => {
            let graph = discourse(lex, &lines);
            let resolved: Vec<_> = lines
                .iter()
                .zip(&graph.sentences)
                .map(|(line, p)| {
                    if p.antecedent.is_some() {
                        if let Some((_, rest)) = line.split_once(' ') {
                            return format!("{} {rest}", p.terms[0]);
                        }
                    }
                    line.clone()
                })
                .collect();
            let (text, ids) = theme(&resolved)?;
            let why = if ids.len() == 2 {
                "The same task was attempted alone and then together"
            } else {
                "The same character faced a setback, continued trying and succeeded"
            };
            (text.into(), ids, why)
        }
        _ if q.contains("mean") => {
            let word = vocabulary::target(q)
                .or_else(|| q.strip_prefix("what does ")?.strip_suffix(" mean"))?;
            if word.is_empty() || !word.chars().all(char::is_alphabetic) {
                return None;
            }
            let (text, i) = lexicon_semantica::passage::local_definition(&lines, word)?;
            (
                text,
                vec![i, i + 1],
                "The next sentence describes the unfamiliar term",
            )
        }
        _ => {
            let question = q.strip_prefix("why did ")?;
            let (actor, _) = question.split_once(' ')?;
            let goal = proposition(lex, question);
            if goal.negative {
                return None;
            }
            let graph = discourse(lex, &lines);
            let mut hits = Vec::new();
            for (i, pair) in lines.windows(2).enumerate() {
                let first = pair[0].trim_end_matches('.').to_lowercase();
                let Some(prefix) = lexicon_dialogos::intention(&first, actor) else {
                    continue;
                };
                let action = &graph.sentences[i + 1];
                if action.negative || !aligned(lex, &goal.terms, &action.terms) {
                    continue;
                }
                let purpose = first
                    .strip_prefix(actor)?
                    .trim_start()
                    .strip_prefix(prefix)?;
                if purpose.is_empty()
                    || purpose
                        .split_whitespace()
                        .any(|w| matches!(w, "not" | "but" | "never" | "or" | "if" | "instead"))
                {
                    continue;
                }
                hits.push((format!("To {purpose}"), vec![i, i + 1]));
            }
            if hits.len() != 1 {
                return None;
            }
            let (text, ids) = hits.pop()?;
            (
                text,
                ids,
                "This is a possible motive based on the preceding goal and the same person's next action",
            )
        }
    };
    let reason = format!(
        "{how}. {}",
        ids.iter()
            .map(|&i| format!("Sentence {} says “{}”", i + 1, lines[i]))
            .collect::<Vec<_>>()
            .join(" ")
    );
    Some(Answer { text, reason, ids })
}
