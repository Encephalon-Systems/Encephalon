//! Evaluation. Each domain enumerates its candidates and filters them through
//! the conjunction.
//!
//! Candidate enumeration is the only place performance matters: the lexicon
//! holds ~160k words and the catalogue ~127k patterns, so a predicate that can
//! narrow the search does so BEFORE the generic filter runs. `tag NounSg` uses
//! the lexicon's own by-type index rather than walking every word, and
//! `kind_of mammal` walks the taxonomy's hyponyms rather than testing every
//! word against it.

use super::{Domain, Predicate, Query};
use crate::lexicon::semantics::WordNet;
use crate::lexicon::{Lexicon, WordType};
use crate::validator::Validator;

/// One result. `detail` carries the derivation where there is one to carry —
/// a similarity score is meaningless without the ancestor that justifies it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub item: String,
    pub detail: Option<String>,
}

/// The result of a query.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub domain: Domain,
    pub rows: Vec<Row>,
    /// How many matched BEFORE `limit` was applied, so a truncated answer can
    /// say so instead of implying it is complete.
    pub total: usize,
}

impl Answer {
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn truncated(&self) -> bool {
        self.rows.len() < self.total
    }
}

pub fn run(q: &Query, lexicon: &Lexicon, sentences: &[String]) -> Answer {
    let rows = match q.domain {
        Domain::Words => words(q, lexicon),
        Domain::Patterns => patterns(q, lexicon),
        Domain::Sentences => sentence_rows(q, lexicon, sentences),
    };
    let total = rows.len();
    let rows = match q.limit {
        Some(n) => rows.into_iter().take(n).collect(),
        None => rows,
    };
    Answer { domain: q.domain, rows, total }
}

fn parse_tag(name: &str) -> Option<WordType> {
    use WordType::*;
    Some(match name.to_lowercase().as_str() {
        "nounsg" => NounSg,
        "nounpl" => NounPl,
        "propernoun" => ProperNoun,
        "verbbase" => VerbBase,
        "verbsg" => VerbSg,
        "verbpl" => VerbPl,
        "verbpast" => VerbPast,
        "verbing" => VerbIng,
        "verbbe" => VerbBe,
        "auxiliary" => Auxiliary,
        "adjective" => Adjective,
        "adverb" => Adverb,
        "determiner" => Determiner,
        "preposition" => Preposition,
        "conjunction" => Conjunction,
        "pronounsubj" => PronounSubj,
        "pronounobj" => PronounObj,
        "questionword" => QuestionWord,
        "number" => Number,
        "ordinal" => Ordinal,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// words
// ---------------------------------------------------------------------------

fn words(q: &Query, lexicon: &Lexicon) -> Vec<Row> {
    let wn = WordNet::new();

    // Narrow FIRST. Walking 160k words to test `kind_of mammal` is pointless
    // when the taxonomy can hand back the answer set directly.
    let mut candidates: Option<Vec<String>> = None;
    for p in &q.predicates {
        match p {
            Predicate::KindOf(cat) => {
                let mut kinds = wn.get_hyponyms(cat);
                kinds.push(cat.clone());
                candidates = Some(narrow(candidates, kinds));
            }
            Predicate::Tag(t) => {
                if let Some(wt) = parse_tag(t) {
                    candidates = Some(narrow(candidates, lexicon.list_words_by_type(&wt)));
                }
            }
            _ => {}
        }
    }
    // Nothing narrowed the search: fall back to the taxonomy's concepts rather
    // than the whole lexicon. Every remaining predicate is taxonomy-based, so a
    // word outside it could not match anyway, and this keeps an unbounded query
    // from walking 160k entries.
    let candidates = candidates.unwrap_or_else(|| wn.concepts());

    let mut rows = Vec::new();
    for w in candidates {
        let mut detail = None;
        if q.predicates.iter().all(|p| word_matches(p, &w, lexicon, &wn, &mut detail)) {
            rows.push(Row { item: w, detail });
        }
    }
    rows.sort_by(|a, b| a.item.cmp(&b.item));
    rows.dedup_by(|a, b| a.item == b.item);
    rows
}

fn narrow(existing: Option<Vec<String>>, incoming: Vec<String>) -> Vec<String> {
    match existing {
        None => incoming,
        Some(cur) => cur.into_iter().filter(|w| incoming.contains(w)).collect(),
    }
}

fn word_matches(
    p: &Predicate,
    w: &str,
    lexicon: &Lexicon,
    wn: &WordNet,
    detail: &mut Option<String>,
) -> bool {
    match p {
        Predicate::Tag(t) => match parse_tag(t) {
            Some(wt) => lexicon.has_type(w, &wt),
            None => false,
        },
        Predicate::KindOf(cat) => wn.is_a(w, cat),
        Predicate::Property(prop) => wn
            .get_properties(w)
            .iter()
            .any(|x| x.eq_ignore_ascii_case(prop)),
        Predicate::Field(f) => wn
            .get_semantic_field(w)
            .is_some_and(|got| format!("{got:?}").eq_ignore_ascii_case(f)),
        Predicate::SimilarTo(other, cmp, n) => match wn.similarity(w, other) {
            Some((score, shared)) => {
                let hit = cmp.test(score, *n);
                if hit {
                    *detail = Some(match shared {
                        Some(a) => format!("{score:.3} via {a}"),
                        None => format!("{score:.3} (no shared ancestor)"),
                    });
                }
                hit
            }
            // Outside the taxonomy is UNJUDGEABLE, not dissimilar — it cannot
            // satisfy a similarity test in either direction.
            None => false,
        },
        Predicate::Not(inner) => !word_matches(inner, w, lexicon, wn, detail),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// patterns
// ---------------------------------------------------------------------------

fn patterns(q: &Query, lexicon: &Lexicon) -> Vec<Row> {
    let mut rows = Vec::new();
    for pat in &lexicon.patterns {
        if q.predicates.iter().all(|p| pattern_matches(p, pat)) {
            rows.push(Row {
                item: pat.name.clone(),
                detail: Some(format!(
                    "{:?} [{}]",
                    pat.purpose,
                    pat.types
                        .iter()
                        .map(|t| format!("{t:?}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            });
        }
    }
    rows
}

fn pattern_matches(p: &Predicate, pat: &crate::lexicon::Pattern) -> bool {
    match p {
        Predicate::Purpose(want) => format!("{:?}", pat.purpose).eq_ignore_ascii_case(want),
        Predicate::Slot(want) => match parse_tag(want) {
            Some(wt) => pat.types.contains(&wt),
            None => false,
        },
        Predicate::Len(cmp, n) => cmp.test(pat.types.len() as f64, *n),
        Predicate::Named(sub) => pat.name.to_lowercase().contains(sub),
        Predicate::Not(inner) => !pattern_matches(inner, pat),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// sentences
// ---------------------------------------------------------------------------

fn sentence_rows(q: &Query, lexicon: &Lexicon, sentences: &[String]) -> Vec<Row> {
    let validator = Validator::new(lexicon);
    let mut rows = Vec::new();
    for s in sentences {
        if q.predicates
            .iter()
            .all(|p| sentence_matches(p, s, &validator))
        {
            rows.push(Row { item: s.clone(), detail: None });
        }
    }
    rows
}

fn sentence_matches(p: &Predicate, s: &str, v: &Validator) -> bool {
    match p {
        Predicate::Valid => v.is_valid(s),
        // Matched on TOKENS, not the raw string: `contains because` must find
        // "because," too, and a raw substring test would also match inside
        // another word.
        Predicate::Contains(word) => {
            crate::utils::split_words(&crate::utils::downcase_atom(s))
                .iter()
                .any(|t| t == word)
        }
        Predicate::Not(inner) => !sentence_matches(inner, s, v),
        _ => false,
    }
}
