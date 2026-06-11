// answer/dictionary.rs - Word definitions, synonyms, and antonyms from the
// dictionary/thesaurus KB.

use crate::lexicon::{Lexicon, WordType};

/// Which thesaurus relation a query is asking for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    Synonym,
    Antonym,
}

/// Answer a definitional query, or None when the word isn't in the dictionary.
/// The reply is the definition followed by whatever thesaurus relations are
/// available — synonyms, antonyms, broader terms (hypernyms) and narrower terms
/// (hyponyms) — each on its own line and only when it has entries.
pub fn try_definition(lexicon: &Lexicon, target: &str) -> Option<String> {
    let word = target.split_whitespace().last().unwrap_or(target);
    let entry = lexicon.lookup(word)?;

    let mut relations = String::new();
    push_relation(&mut relations, "Synonyms", &entry.synonyms());
    push_relation(&mut relations, "Antonyms", &entry.antonyms());
    push_relation(&mut relations, "Broader", &entry.hypernyms);
    push_relation(&mut relations, "Narrower", &entry.hyponyms);

    let defs = entry.definitions();
    if defs.is_empty() {
        // No gloss, but if we know how the word relates to others (e.g. "animal"
        // has many narrower terms), still answer with those rather than bail.
        if relations.is_empty() {
            return None;
        }
        return Some(format!("{}{}", word, relations));
    }
    let body: Vec<String> = defs
        .iter()
        .take(3)
        .map(|(pos, def)| format!("({}) {}", pos_label(pos), def))
        .collect();
    Some(format!("{} — {}{}", word, body.join("; "), relations))
}

/// Append a `label: a, b, c` line to `out` when `words` is non-empty, capping a
/// long list (hyponyms can run to dozens) and marking the overflow with "…".
fn push_relation(out: &mut String, label: &str, words: &[String]) {
    const MAX: usize = 8;
    if words.is_empty() {
        return;
    }
    let shown = words.iter().take(MAX).cloned().collect::<Vec<_>>().join(", ");
    out.push_str(&format!("\n{}: {}", label, shown));
    if words.len() > MAX {
        out.push_str(", …");
    }
}

/// Answer a synonym/antonym query. Always returns a sentence: the word list
/// when known, otherwise a plain "I don't have ..." note so the caller doesn't
/// fall through to grammar feedback on a perfectly clear request.
pub fn relation_answer(lexicon: &Lexicon, rel: Relation, target: &str) -> String {
    let word = target.split_whitespace().last().unwrap_or(target);
    let (words, label) = match rel {
        Relation::Synonym => (lexicon.synonyms(word), "synonyms"),
        Relation::Antonym => (lexicon.antonyms(word), "antonyms"),
    };
    if !words.is_empty() {
        return format!("{} for \"{}\": {}.", capitalize(label), word, words.join(", "));
    }
    // Empty: distinguish a word we simply have no relations for from one the
    // dictionary has never heard of (`define` synthesizes a gloss for any word
    // the engine knows, so a non-empty result means the word is known).
    if lexicon.define(word).is_empty() {
        format!("I don't have an entry for \"{}\" yet.", word)
    } else {
        format!("I don't have any {} listed for \"{}\".", label, word)
    }
}

/// Capitalize the first ASCII letter of a label ("synonyms" -> "Synonyms").
fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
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
