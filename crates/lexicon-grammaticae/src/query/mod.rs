//! A small query language over the engine's three data surfaces.
//!
//! The engine already holds a great deal that is only reachable by writing
//! Rust: which words carry which tags, which of ~127k patterns have a given
//! shape, what the taxonomy says about a concept. This exposes all of it
//! through one syntax:
//!
//! ```text
//! words where tag NounSg and kind_of mammal
//! words where similar_to dog > 0.7
//! patterns where purpose Question and slot VerbBe and len < 5
//! sentences where valid and contains because
//! ```
//!
//! # Why the domain is named first
//!
//! The three surfaces have DIFFERENT domains — a word, a pattern and a
//! sentence are not the same kind of thing, and no single-variable model
//! unifies them without lying about one. Naming the domain up front keeps each
//! predicate honestly typed: `tag` means nothing for a sentence, `contains`
//! means nothing for a word, and the parser says so rather than silently
//! returning nothing.
//!
//! # Boundaries
//!
//! This lives in the ENGINE, so it queries what the engine owns: the lexicon,
//! the pattern table and the WordNet-style taxonomy. It does NOT know about
//! Lexi's learned facts — that would reverse the crate dependency. The
//! `sentences` domain is evaluated over a caller-supplied slice rather than
//! reading files itself, so the engine gains no I/O and callers (the `lg`
//! shell, prose_scan, Lexi) decide where prose comes from.

mod eval;
mod parse;

pub use eval::{Answer, Row};
pub use parse::ParseError;

use crate::lexicon::Lexicon;

/// Which surface a query runs over. Named first in the syntax because the
/// predicates that follow only make sense for one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    /// Lexicon entries and the taxonomy hanging off them.
    Words,
    /// The pattern catalogue.
    Patterns,
    /// Prose supplied by the caller.
    Sentences,
}

impl Domain {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "words" | "word" => Some(Domain::Words),
            "patterns" | "pattern" => Some(Domain::Patterns),
            "sentences" | "sentence" => Some(Domain::Sentences),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Domain::Words => "words",
            Domain::Patterns => "patterns",
            Domain::Sentences => "sentences",
        }
    }
}

/// How a numeric predicate compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
}

impl Cmp {
    fn test(self, lhs: f64, rhs: f64) -> bool {
        match self {
            Cmp::Gt => lhs > rhs,
            Cmp::Ge => lhs >= rhs,
            Cmp::Lt => lhs < rhs,
            Cmp::Le => lhs <= rhs,
            // Deliberately a tolerance rather than `==`: these are scores, and
            // exact float equality is never what a caller means.
            Cmp::Eq => (lhs - rhs).abs() < 1e-9,
        }
    }
}

/// A single test. Which variants are legal depends on the domain — see
/// [`Query::parse`], which rejects a mismatch instead of quietly finding
/// nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum Predicate {
    // --- words -------------------------------------------------------------
    /// `tag NounSg` — the word has this part of speech among its readings.
    Tag(String),
    /// `kind_of mammal` — taxonomic is-a, transitively.
    KindOf(String),
    /// `property warm-blooded` — a property the taxonomy states of it.
    Property(String),
    /// `field Liquid` — its semantic field.
    Field(String),
    /// `similar_to dog > 0.7` — Wu-Palmer similarity, with the comparison.
    SimilarTo(String, Cmp, f64),

    // --- patterns ----------------------------------------------------------
    /// `purpose Question`
    Purpose(String),
    /// `slot VerbBe` — some slot admits this type.
    Slot(String),
    /// `len < 5` — number of slots.
    Len(Cmp, f64),
    /// `named foo` — substring of the pattern name.
    Named(String),

    // --- sentences ---------------------------------------------------------
    /// `valid` — the validator accepts it.
    Valid,
    /// `contains because` — the token appears (matched on TOKENS, not the raw
    /// string, so punctuation cannot hide it).
    Contains(String),

    // --- any ---------------------------------------------------------------
    /// `not <predicate>`
    Not(Box<Predicate>),
}

/// A parsed query: a domain plus a conjunction of predicates.
///
/// Only AND is supported between predicates. That is a deliberate v1 limit —
/// OR invites a query planner, and every question asked of this engine so far
/// has been a conjunction. `not` covers the common negative case.
#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    pub domain: Domain,
    pub predicates: Vec<Predicate>,
    /// `limit 20`; `None` means every match.
    pub limit: Option<usize>,
}

impl Query {
    /// Parse a query, or explain what is wrong with it.
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        parse::parse(input)
    }

    /// Run against the engine. `sentences` is only consulted for the
    /// `sentences` domain and may be empty otherwise.
    pub fn run(&self, lexicon: &Lexicon, sentences: &[String]) -> Answer {
        eval::run(self, lexicon, sentences)
    }
}

/// Parse and run in one step.
pub fn query(lexicon: &Lexicon, input: &str, sentences: &[String]) -> Result<Answer, ParseError> {
    Ok(Query::parse(input)?.run(lexicon, sentences))
}
