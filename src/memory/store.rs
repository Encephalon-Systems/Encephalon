// src/memory/store.rs - Reading and writing the long-term memory file.
//
// Tab-separated, one fact per line, with a version header:
//
//     # lexi-memory v1
//     joey	has_name	joey	1.000	1753670000
//     dog	is_a	animal	1.000	1753670001
//
// Hand-rolled rather than serde: the crate carries no serde dependency (the
// only serialization in the tree is the quarantined postcard recorders behind
// the `ml` feature), and adding one for five scalar fields would cost more than
// it saves. The format is deliberately greppable and diffable so a stored
// memory can be inspected — and corrected — by hand.
//
// ROBUSTNESS. A memory file is written by one process and read by the next, so
// it must tolerate damage without losing everything: a malformed line is
// SKIPPED, not fatal. Losing one fact to a truncated write beats refusing to
// start. A missing file is simply an empty memory, so first run needs no setup.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use super::{Fact, LongTermMemory, Relation};

const HEADER: &str = "# lexi-memory v1";
/// Stand-ins for characters that would otherwise break the line format.
const TAB_ESCAPE: &str = "\\t";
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
        .replace('\t', TAB_ESCAPE)
        .replace('\n', NEWLINE_ESCAPE)
}

fn unescape(s: &str) -> String {
    // Single pass so an escaped backslash cannot be re-interpreted.
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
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
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // A damaged line is skipped, never fatal — see the header note.
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() != 5 {
            continue;
        }
        let (Ok(confidence), Ok(learned_at)) = (parts[3].parse::<f32>(), parts[4].parse::<i64>())
        else {
            continue;
        };
        let subject = unescape(parts[0]);
        let object = unescape(parts[2]);
        if subject.is_empty() || object.is_empty() {
            continue;
        }
        facts.push(Fact {
            subject,
            relation: Relation::parse(&unescape(parts[1])),
            object,
            confidence: confidence.clamp(0.0, 1.0),
            learned_at,
        });
    }
    Ok(LongTermMemory::from_facts(facts))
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

    let mut text = String::from(HEADER);
    text.push('\n');
    for f in memory.facts() {
        text.push_str(&format!(
            "{}\t{}\t{}\t{:.3}\t{}\n",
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
