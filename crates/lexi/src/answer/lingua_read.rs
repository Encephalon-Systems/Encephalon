//! The engine as Lingua's reader. Rewrite slot prompts with the grammar
//! engine's own tagging and the thesaurus and taxonomy, into words it knows.
//!
//! Three steps, each RECORDED so `:lingua` and "why?" can show it:
//!
//! * SYNONYMS — an unknown word becomes a vocabulary word through the
//!   thesaurus ("exhausted" -> tired, "attempted" -> tried): matched on the
//!   base form, re-inflected to the same form, same part of speech, at most
//!   two hops. Never an antonym, and never a negation word moved or lost.
//! * TRIMMING — words that change nothing Lingua can say are dropped: an
//!   unknown adverb or interjection ("honestly"), an adjective before an
//!   activity, and a trailing prepositional phrase ("on weekends").
//! * SLOTS — an activity Lingua's own list lacks is still an activity when
//!   the concept graph files it under a sport or game (taught facts
//!   included), or when it is the -ing form of a verb after like/love/went/
//!   tried ("I like jogging").
//!
//! Anything else unknown is an error naming the word, and Lingua declines as
//! it always did. The caller tries the RAW prompt first, so a prompt Lingua
//! already reads is never rewritten.

use lexicon_grammaticae::lexicon::WordType;
use lexicon_grammaticae::roles::verb_lemma;
use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::{resolve_like_validator, Lexicon};

/// A prompt as rewritten for Lingua.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// What Lingua is given.
    pub text: String,
    /// What was changed, in order, said for the user.
    pub steps: Vec<String>,
    /// Words read as activities that Lingua's own list does not hold.
    pub activities: Vec<String>,
}

/// The ancestors that make a concept an activity.
pub const ACTIVITY_KINDS: &[&str] = &["sport", "game", "hobby", "activity", "pastime", "recreation", "exercise"];

/// Words after which an -ing verb names an activity: "I like JOGGING", "I
/// went KAYAKING", "I tried ARCHERY" is the taxonomy's job.
const INTEREST: &[&str] = &[
    "like", "likes", "love", "enjoy", "dislike", "went", "tried", "try", "learn", "practice",
];

/// Words that carry polarity; never dropped, never produced.
const NEGATION: &[&str] = &["not", "never", "no", "nobody", "nothing", "neither", "nor", "n't"];

fn class(t: &WordType) -> u8 {
    use WordType::*;
    match t {
        VerbBase | VerbPl | VerbSg | VerbPast | VerbIng => 1,
        Adjective => 2,
        Adverb => 3,
        Interjection => 4,
        NounSg | NounPl => 5,
        _ => 0,
    }
}

/// Read `prompt` into Lingua's vocabulary. `kind_of` answers whether a word
/// is an activity by the concept graph, naming the kind ("sport").
pub fn read(
    prompt: &str,
    vocab: &[String],
    lex: &Lexicon,
    kind_of: &dyn Fn(&str) -> Option<String>,
) -> Result<Reading, String> {
    // Generic prose words cannot replace the dialogue templates' verbs.
    let vocab = &vocab[..vocab.len().min(73)];
    let listed = |w: &str| super::social::activity(w);
    let in_vocab = |w: &str| vocab.iter().any(|v| v == w);
    let mut steps = Vec::new();
    let mut activities = Vec::new();
    let mut sentences = Vec::new();
    for sentence in split_sentences(prompt) {
        let sentence = sentence.trim();
        let mark = sentence.chars().last().filter(|c| matches!(c, '.' | '!' | '?'));
        let (mut words, mut tags) = resolve_like_validator(lex, sentence);
        // "do not" is "don't" to Lingua, which has no "not".
        let mut k = 0;
        while k + 1 < words.len() {
            if words[k] == "do" && words[k + 1] == "not" {
                words.splice(k..k + 2, ["don't".to_string()]);
                tags.remove(k + 1);
            }
            k += 1;
        }
        let typed: Vec<&str> = sentence
            .split_whitespace()
            .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''))
            .collect();
        let mut out: Vec<String> = Vec::new();
        let mut i = 0;
        while i < words.len() {
            let (w, t) = (words[i].as_str(), &tags[i]);
            // A name keeps its capital: that is how Lingua finds its person.
            if *t == WordType::ProperNoun {
                if let Some(name) = typed.iter().find(|o| o.eq_ignore_ascii_case(w) && o.starts_with(char::is_uppercase)) {
                    out.push(name.to_string());
                    i += 1;
                    continue;
                }
            }
            if in_vocab(w) || listed(w) {
                out.push(w.to_string());
                i += 1;
                continue;
            }
            if let Some(kind) = kind_of(w) {
                steps.push(format!("“{w}” is an activity (a kind of {kind})"));
                activities.push(w.to_string());
                out.push(w.to_string());
                i += 1;
                continue;
            }
            let after_interest = out.last().is_some_and(|p| INTEREST.contains(&p.as_str()));
            if w.ends_with("ing") && after_interest {
                let stem = verb_lemma(lex, w, &WordType::VerbIng);
                if stem != w && lex.has_type(&stem, &WordType::VerbBase) {
                    steps.push(format!("“{w}” is an activity (doing “{stem}”, after “{}”)", out.last().unwrap()));
                    activities.push(w.to_string());
                    out.push(w.to_string());
                    i += 1;
                    continue;
                }
            }
            if NEGATION.contains(&w) {
                return Err(format!("“{w}” (a negation is never dropped)"));
            }
            if let Some((x, via)) = synonym(lex, vocab, w, t) {
                steps.push(match via {
                    None => format!("“{w}” → “{x}” (thesaurus)"),
                    Some(v) => format!("“{w}” → “{x}” (thesaurus, by way of “{v}”)"),
                });
                out.push(x);
                i += 1;
                continue;
            }
            if matches!(t, WordType::Adverb | WordType::Interjection) {
                steps.push(format!("dropped “{w}”"));
                i += 1;
                continue;
            }
            let next_is_activity = words.get(i + 1).is_some_and(|n| listed(n) || kind_of(n).is_some());
            if *t == WordType::Adjective && next_is_activity {
                steps.push(format!("dropped “{w}”"));
                i += 1;
                continue;
            }
            // A trailing prepositional phrase: the preposition, then only
            // noun-phrase words to the end, none of them a name or activity.
            if *t == WordType::Preposition {
                let rest = i + 1..words.len();
                let np = !rest.is_empty()
                    && rest.clone().all(|j| {
                        matches!(tags[j], WordType::Determiner | WordType::Adjective | WordType::NounSg
                            | WordType::NounPl | WordType::Number)
                            && !listed(&words[j])
                            && kind_of(&words[j]).is_none()
                    });
                if np {
                    steps.push(format!("dropped “{}”", words[i..].join(" ")));
                    break;
                }
            }
            return Err(format!("“{w}”"));
        }
        if out.is_empty() {
            return Err("nothing left to read".into());
        }
        let mut text = out.join(" ");
        text.push(mark.unwrap_or('.'));
        sentences.push(text);
    }
    if sentences.is_empty() {
        return Err("nothing to read".into());
    }
    Ok(Reading { text: sentences.join(" "), steps, activities })
}

/// A vocabulary word meaning `w`, in `w`'s form and part of speech, with the
/// intermediate word when it took two hops. Forward edges (the word's own
/// synonyms) before back edges (a vocabulary word listing it).
fn synonym(lex: &Lexicon, vocab: &[String], w: &str, t: &WordType) -> Option<(String, Option<String>)> {
    let c = class(t);
    if c == 0 {
        return None;
    }
    let base = if c == 1 { verb_lemma(lex, w, t) } else { w.to_string() };
    let same_class = |x: &str| lex.get_types(x).is_some_and(|ts| ts.iter().any(|y| class(y) == c));
    // The vocabulary word in `w`'s own form whose base is `cand`.
    let form_of = |cand: &str| -> Option<String> {
        vocab
            .iter()
            .filter(|x| !NEGATION.contains(&x.as_str()) && x.as_str() != "don't")
            .find(|x| match t {
                WordType::VerbPast | WordType::VerbSg | WordType::VerbIng => {
                    lex.has_type(x, t) && verb_lemma(lex, x, t) == cand
                }
                _ => x.as_str() == cand && same_class(x),
            })
            .cloned()
    };
    let neighbours = |b: &str| -> Vec<String> {
        let mut n = lex.synonyms(b);
        n.extend(vocab.iter().filter(|v| lex.synonyms(v).iter().any(|s| s == b)).cloned());
        n
    };
    // Never into a word the source is the OPPOSITE of.
    let opposed = lex.antonyms(&base);
    let ok = |x: &String| !opposed.contains(x);
    if let Some(x) = neighbours(&base).iter().filter_map(|n| form_of(n)).find(ok) {
        return Some((x, None));
    }
    for hop in lex.synonyms(&base).into_iter().take(10).filter(|h| same_class(h)) {
        if let Some(x) = neighbours(&hop).iter().filter(|n| **n != base).filter_map(|n| form_of(n)).find(ok) {
            return Some((x, Some(hop)));
        }
    }
    None
}
