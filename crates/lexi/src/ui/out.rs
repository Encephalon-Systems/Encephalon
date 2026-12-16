//! What a turn PRODUCES, independent of how it is drawn.
//!
//! The REPL used to `println!` straight from every command handler, which tied
//! the content to one terminal style. Handlers now return `Entry`s and each
//! front end renders them: `plain` with ANSI colour, exactly as before, and
//! `tui` into a full-screen transcript. One set of handlers, two views, so the
//! two can never disagree about WHAT was said, only about how it looks.

/// The role a piece of text plays. A front end maps each to its own style;
/// the handlers never name a colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Dim,
    Bold,
    /// Content worth looking at: a fact, a definition, a command example.
    Accent,
    /// A heading inside a detail view.
    Heading,
    Good,
    Warn,
    Bad,
    /// A symbol or count: an element symbol, a particle symbol.
    Symbol,
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub text: String,
    pub tone: Tone,
}

pub type Line = Vec<Seg>;

pub fn seg(text: impl Into<String>, tone: Tone) -> Seg {
    Seg { text: text.into(), tone }
}

/// One line of segments.
pub fn line(segs: impl IntoIterator<Item = Seg>) -> Line {
    segs.into_iter().collect()
}

/// A line that is a single segment.
pub fn one(text: impl Into<String>, tone: Tone) -> Line {
    vec![seg(text, tone)]
}

#[derive(Clone, Debug)]
pub enum Entry {
    /// Lexi's answer to the turn.
    Reply(String),
    /// A remark AFTER the reply that must never read as part of it (the sense
    /// checker's "odd, but I'll take it").
    Aside(String),
    /// Structured output of a `:command`, line by line.
    Detail(Vec<Line>),
    /// Housekeeping: save reports, usage hints, model notes.
    Note(String, Tone),
}
