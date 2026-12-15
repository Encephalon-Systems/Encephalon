// answer/dictionary.rs - Word definitions, synonyms, and antonyms from the
// dictionary/thesaurus KB.

use lexicon_grammaticae::lexicon::{Lexicon, WordType};

/// Which thesaurus relation a query is asking for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    Synonym,
    Antonym,
}

/// Whether `target` is a plausible NOUN PHRASE, i.e. a head noun optionally
/// preceded by determiners, adjectives or numbers.
///
/// The head is taken as the LAST word so "what is a domestic cat" answers about
/// "cat". Without this guard that same rule turns any leftover phrase into a
/// confident wrong answer: "what are we talking about" left the target "we
/// talking about", whose last word is "about", and Lexi cheerfully defined the
/// adverb "about". A wrong answer is worse than no answer, so anything with a
/// pronoun or verb among the modifiers is refused.
fn is_noun_phrase(lexicon: &Lexicon, target: &str) -> bool {
    let words: Vec<&str> = target.split_whitespace().collect();
    if words.len() <= 1 {
        return true;
    }
    words[..words.len() - 1].iter().all(|w| {
        lexicon.has_type(w, &WordType::Determiner)
            || lexicon.has_type(w, &WordType::Adjective)
            || lexicon.has_type(w, &WordType::Number)
            || lexicon.has_type(w, &WordType::NounSg)
            || lexicon.has_type(w, &WordType::NounPl)
    })
}

/// Answer a definitional query, or None when the word isn't in the dictionary.
/// The reply is the definition followed by whatever thesaurus relations are
/// available — synonyms, antonyms, broader terms (hypernyms) and narrower terms
/// (hyponyms) — each on its own line and only when it has entries.
pub fn try_definition(lexicon: &Lexicon, target: &str) -> Option<String> {
    if !is_noun_phrase(lexicon, target) {
        return None;
    }
    let word = target.split_whitespace().last().unwrap_or(target);
    let entry = lexicon.lookup(word)?;

    let mut relations = String::new();
    push_relation(&mut relations, "Synonyms", &entry.synonyms());
    push_relation(&mut relations, "Antonyms", &entry.antonyms());
    push_relation(&mut relations, "Broader", &entry.hypernyms);
    push_relation(&mut relations, "Narrower", &entry.hyponyms);

    // A bulk-import PLACEHOLDER ("a thing or concept: an arjun") is not a
    // meaning, and presenting it as one answered "Who is Arjun?" with junk.
    let defs: Vec<_> = entry
        .definitions()
        .into_iter()
        .filter(|(_, def)| !lexicon_grammaticae::lexicon::thesaurus::is_placeholder_gloss(word, def))
        .collect();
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

#[cfg(test)]
mod tests {
    use super::*;
    use lexicon_grammaticae::lexicon::Lexicon;

    fn lex() -> Lexicon {
        let mut l = Lexicon::new();
        l.load_all();
        l
    }

    #[test]
    fn a_head_word_is_only_taken_from_a_real_noun_phrase() {
        let l = lex();
        // The head-word rule is what makes "a domestic cat" answer about "cat".
        assert!(is_noun_phrase(&l, "cat"));
        assert!(is_noun_phrase(&l, "the cat"));
        // ... and what turned leftover clause material into a confident wrong
        // answer: "what are we talking about" left "we talking about", whose
        // last word is the adverb "about".
        assert!(!is_noun_phrase(&l, "we talking about"));
        assert!(try_definition(&l, "we talking about").is_none());
    }
}
