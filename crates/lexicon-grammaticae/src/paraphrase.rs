//! Contextual normalization for passage comparisons. Keep word order,
//! participants, numbers, modal verbs and prepositions.
use crate::{Lexicon, WordType::*, resolve_like_validator, roles::verb_lemma};

pub fn terms(lex: &Lexicon, text: &str) -> (Vec<String>, bool) {
    let active = crate::rephrase::active_voice(text);
    let (words, tags) = resolve_like_validator(lex, active.as_deref().unwrap_or(text));
    let mut result = Vec::new();
    let mut negative = false;
    for (i, (word, tag)) in words.iter().zip(&tags).enumerate() {
        let w = word.as_str();
        if matches!(w, "a" | "an" | "the") {
            continue;
        }
        if matches!(w, "do" | "does" | "did") && words.get(i + 1).is_some_and(|w| w == "not") {
            continue;
        }
        if matches!(w, "not" | "didn't" | "don't" | "doesn't") && !negative {
            negative = true;
            continue;
        }
        let base = match tag {
            VerbPast | VerbSg | VerbPl | VerbIng | VerbBase => verb_lemma(lex, w, tag),
            VerbBe => "be".into(),
            NounPl => lex.singular_of(w),
            _ => word.clone(),
        };
        result.push(base);
    }
    (result, negative)
}

/// Use only direct, same-part-of-speech thesaurus edges. A caller must
/// establish the surrounding context before exercising this substitution.
pub fn equivalent(lex: &Lexicon, a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if ![VerbBase, Adjective, Adverb, NounSg]
        .iter()
        .any(|t| lex.has_type(a, t) && lex.has_type(b, t))
    {
        return false;
    }
    let related = |x: &str, y: &str| lex.synonyms(x).iter().any(|s| s == y);
    let opposed = |x: &str, y: &str| lex.antonyms(x).iter().any(|s| s == y);
    !opposed(a, b) && !opposed(b, a) && (related(a, b) || related(b, a))
}
