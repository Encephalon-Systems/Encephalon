// answer/dictionary.rs - Word definitions from the dictionary KB.

use crate::lexicon::{Lexicon, WordType};

/// Answer a definitional query, or None when the word isn't in the dictionary.
pub fn try_definition(lexicon: &Lexicon, target: &str) -> Option<String> {
    let word = target.split_whitespace().last().unwrap_or(target);
    let defs = lexicon.define(word);
    if defs.is_empty() {
        return None;
    }
    let body: Vec<String> = defs
        .iter()
        .take(3)
        .map(|(pos, def)| format!("({}) {}", pos_label(pos), def))
        .collect();
    Some(format!("{} — {}", word, body.join("; ")))
}

/// A short, human part-of-speech label for a definition line.
pub fn pos_label(t: &WordType) -> &'static str {
    use WordType::*;
    match t {
        NounSg | NounPl => "noun",
        VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe => "verb",
        Adjective => "adj",
        Adverb => "adv",
        Preposition => "prep",
        Conjunction => "conj",
        Determiner => "det",
        PronounSubj | PronounObj | PronounSg3 => "pron",
        QuestionWord => "wh",
        Auxiliary => "aux",
        Number => "num",
        Ordinal => "ordinal",
        Interjection => "interj",
        _ => "word",
    }
}
