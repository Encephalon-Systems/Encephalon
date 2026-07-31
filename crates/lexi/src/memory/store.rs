// src/memory/store.rs - Reading and writing the long-term memory file.
//
// A Markdown TABLE, one fact per row:
//
//     # Lexi — long-term memory
//
//     <!-- lexi-memory v2 -->
//
//     | Subject | Relation | Object | Confidence | Learned |
//     | --- | --- | --- | --- | --- |
//     | gizmo | is_a | dog | 1.000 | 1785262603 |
//
// WHY A TABLE AND NOT PROSE. Markdown was chosen so a memory can be read,
// diffed and hand-corrected — it renders anywhere, and it matches the corpus
// format the rest of the project already reads. But the format stays strictly
// LINE-ORIENTED, because that is what makes the robustness rule below possible:
// free-form prose would need a real parser, and a single malformed sentence
// could take the whole file with it.
//
// Hand-rolled rather than serde: the crate carries no serde dependency (the
// only serialization in the tree is the postcard recorders quarantined behind
// the `ml` feature), and five scalar fields do not justify adding one.
//
// ROBUSTNESS. A memory file is written by one process and read by the next, so
// it must tolerate damage without losing everything: a malformed row is
// SKIPPED, not fatal. Losing one fact to a truncated write beats refusing to
// start. This is also what lets the header and separator rows be ignored for
// free — neither has a parseable confidence — so no line-counting is needed. A
// missing file is simply an empty memory, so first run needs no setup.
//
// LEGACY. Stores written by v1 were tab-separated. Those rows are still read,
// so an existing memory survives the format change and is rewritten as
// Markdown on the next save.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use super::{Fact, LongTermMemory, Relation};

const TITLE: &str = "# Lexi — long-term memory";
const VERSION: &str = "<!-- lexi-memory v2 -->";
const HEADER: &str = "| Subject | Relation | Object | Confidence | Learned |";
const SEPARATOR: &str = "| --- | --- | --- | --- | --- |";
/// Stand-in for the column separator when it appears inside a value.
const PIPE_ESCAPE: &str = "\\|";
const NEWLINE_ESCAPE: &str = "\\n";

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "memory store i/o error: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        StoreError::Io(e)
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('|', PIPE_ESCAPE)
        .replace('\n', NEWLINE_ESCAPE)
        .replace('\t', " ")
}

fn unescape(s: &str) -> String {
    // Single pass, so an escaped backslash cannot be re-interpreted.
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('|') => out.push('|'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Split a table row on UNESCAPED pipes, dropping the leading/trailing empties
/// that `| a | b |` produces.
fn split_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                // Keep the escape intact for `unescape` to resolve later.
                current.push('\\');
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            '|' => fields.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    fields.push(current);
    // `| a | b |` splits to ["", " a ", " b ", ""] — drop the outer empties.
    if fields.first().is_some_and(|f| f.trim().is_empty()) {
        fields.remove(0);
    }
    if fields.last().is_some_and(|f| f.trim().is_empty()) {
        fields.pop();
    }
    fields.into_iter().map(|f| f.trim().to_string()).collect()
}

fn fact_from_fields(parts: &[String]) -> Option<Fact> {
    if parts.len() != 5 {
        return None;
    }
    // An unparseable confidence is what silently rejects the header and
    // separator rows, so they need no special-casing.
    let confidence = parts[3].parse::<f32>().ok()?;
    let learned_at = parts[4].parse::<i64>().ok()?;
    let subject = unescape(&parts[0]);
    let object = unescape(&parts[2]);
    if subject.is_empty() || object.is_empty() {
        return None;
    }
    Some(Fact {
        subject,
        relation: Relation::parse(&unescape(&parts[1])),
        object,
        confidence: confidence.clamp(0.0, 1.0),
        learned_at,
    })
}

/// Read a memory file. A missing file yields an EMPTY memory rather than an
/// error, so a first run needs no setup step.
pub fn load(path: impl AsRef<Path>) -> Result<LongTermMemory, StoreError> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(LongTermMemory::new());
    }
    let text = fs::read_to_string(path)?;
    let mut facts = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("<!--") {
            continue;
        }
        let parts = if line.starts_with('|') {
            split_row(line)
        } else if line.contains('\t') {
            // A v1 (tab-separated) row. Read it so an existing store survives
            // the format change; the next save rewrites it as Markdown.
            line.split('\t').map(|f| f.trim().to_string()).collect()
        } else {
            continue;
        };
        if let Some(f) = fact_from_fields(&parts) {
            facts.push(f);
        }
    }
    Ok(LongTermMemory::from_facts(facts.into_iter().map(migrate).collect()))
}

/// Upgrade a fact written by an older parse.
///
/// Naming used to be stored against the whole possessive PHRASE — "my mother's
/// name" has_property "jovetta" — which is the wrong shape and unreachable,
/// since the query asks about the possessor. Rewriting on load means an
/// existing store keeps working instead of silently holding facts that can
/// never be recalled.
///
/// The name's original capitalisation cannot be recovered (the old writer had
/// already lowercased it), so it stays as stored; re-teaching restores it.
fn migrate(f: Fact) -> Fact {
    if f.relation != Relation::HasProperty {
        return f;
    }
    let Some(possessor) = f
        .subject
        .strip_suffix("'s name")
        .or_else(|| f.subject.strip_suffix("s' name"))
    else {
        return f;
    };
    let possessor = possessor.trim();
    if possessor.is_empty() {
        return f;
    }
    Fact { subject: possessor.to_string(), relation: Relation::HasName, ..f }
}

/// Write the store, creating parent directories as needed.
///
/// Writes to a temporary file and renames, so an interrupted save cannot leave
/// a half-written memory in place of a good one.
pub fn save(memory: &LongTermMemory, path: impl AsRef<Path>) -> Result<(), StoreError> {
    let path = path.as_ref();
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir)?;
        }
    }

    let mut text = String::new();
    text.push_str(TITLE);
    text.push_str("\n\n");
    text.push_str(VERSION);
    text.push_str("\n\n");
    text.push_str(HEADER);
    text.push('\n');
    text.push_str(SEPARATOR);
    text.push('\n');
    for f in memory.facts() {
        text.push_str(&format!(
            "| {} | {} | {} | {:.3} | {} |\n",
            escape(&f.subject),
            escape(f.relation.as_str()),
            escape(&f.object),
            f.confidence,
            f.learned_at
        ));
    }

    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
