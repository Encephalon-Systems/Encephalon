//! Ground vocabulary questions in a passage occurrence and a lexical relation.
use lexicon_grammaticae::{Lexicon, WordType, paraphrase::equivalent, roles::verb_lemma};

pub fn target(q: &str) -> Option<&str> {
    if q.contains("opposite") || q.contains("not mean") {
        return None;
    }
    let tail = if let Some((_, tail)) = q.rsplit_once("meaning of ") {
        tail.trim_start_matches("the word ")
    } else if let Some((_, tail)) = q.rsplit_once("what does ") {
        let (subject, _) = tail.split_once(" mean")?;
        let subject = subject.trim_start_matches("the word ");
        if subject.contains(' ') && !subject.contains(" in the ") {
            return None;
        }
        subject
    } else if q.contains("mean") || q.contains("synonym") {
        q.split_once('“').or_else(|| q.split_once('"'))?.1
    } else {
        return None;
    };
    let word = tail
        .split_whitespace()
        .next()?
        .trim_matches(['“', '”', '"', ',', '?']);
    (!word.is_empty() && word.chars().all(char::is_alphabetic)).then_some(word)
}

fn base(lex: &Lexicon, word: &str) -> String {
    if [WordType::VerbPast, WordType::VerbIng, WordType::VerbSg]
        .iter()
        .any(|t| lex.has_type(word, t))
    {
        verb_lemma(lex, word, &WordType::VerbPast)
    } else {
        word.to_owned()
    }
}

fn phrase(lex: &Lexicon, text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|s| base(lex, s.trim_matches(['.', ',', '"'])))
        .collect()
}

pub fn support(lex: &Lexicon, lines: &[String], q: &str, word: &str, choice: &str) -> Vec<usize> {
    let option = choice
        .split(" (paragraph ")
        .next()
        .unwrap_or(choice)
        .trim()
        .to_lowercase();
    let answer = phrase(lex, &option);
    let root = base(lex, word);
    if answer.is_empty() || answer == [root.clone()] {
        return vec![];
    }
    let clue = q.contains("which word") && q.contains("meaning of");
    let dictionary = !clue
        && ((answer.len() == 1 && equivalent(lex, &root, &answer[0]))
            || lex.define(&root).iter().any(|(_, gloss)| {
                gloss
                    .split(';')
                    .any(|part| phrase(lex, part.trim()) == answer)
            }));
    // Commas can also introduce alternatives. Require lexical support
    // from a synonym edge or a shared defining verb for context clues.
    let related = clue
        && answer.len() == 1
        && !lex.antonyms(&root).contains(&answer[0])
        && (equivalent(lex, &root, &answer[0])
            || lex.define(&root).iter().any(|(tag, gloss)| {
                let Some(first) = gloss.split_whitespace().next() else {
                    return false;
                };
                *tag == WordType::VerbBase
                    && lex.has_type(first, &WordType::VerbBase)
                    && lex.define(&answer[0]).iter().any(|(other, text)| {
                        other == tag && text.split_whitespace().next() == Some(first)
                    })
            }));
    let mut ids = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let text = line.to_lowercase();
        if !text.split(|c: char| !c.is_alphabetic()).any(|w| w == word) {
            continue;
        }
        // A comma-marked reformulation can identify a context clue.
        // Plain "A or B" can instead describe alternatives.
        let restated = related
            && text.split_once(", or ").is_some_and(|(left, right)| {
                let before = left.split_whitespace().last().unwrap_or("");
                let after = right
                    .split(|c: char| !c.is_alphabetic())
                    .next()
                    .unwrap_or("");
                (before == answer[0] && after == word) || (before == word && after == answer[0])
            });
        if dictionary || restated {
            ids.push(i);
        }
    }
    ids
}
