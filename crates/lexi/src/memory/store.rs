// src/memory/store.rs - Reading and writing Lexi's long-term memory.
//
// A memory is a SAVE FILE: Postcard, written to `memories/`, one file per
// store. Postcard is what the rest of the project already persists with — the
// engine's model recorders, lexi_test's runs and its conversation memory — so
// this adds no format to read, debug or version.
//
// WHAT CHANGED, AND WHAT WAS KEPT. The store used to be a Markdown table,
// chosen so a memory could be read, diffed and hand-corrected. That property
// was worth keeping even after the save format became binary, so the table
// WRITER survives as `save_markdown` (an export, not the save path) and the
// table READER survives in `load`, which sniffs the file and falls back to it.
// An existing `lexi_memory.md` therefore keeps working and is rewritten as a
// save file the next time Lexi exits — the same migration discipline the v1
// tab-separated format already got.
//
// ROBUSTNESS. The Markdown format could skip a malformed ROW and keep the rest;
// a binary format cannot, so the guarantee has to come from somewhere else. It
// comes from the write being ATOMIC — serialize fully, write to a temporary
// file, rename over the target — so a reader only ever sees a complete save or
// the previous one. A crashed or truncated write cannot leave a half-file
// where the memory used to be. Both writers go through `write_atomic`, so the
// export path gets the same protection.
//
// A missing file is an EMPTY memory rather than an error, so a first run needs
// no setup step.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Fact, LongTermMemory, Relation};

/// The save file's envelope.
///
/// A magic string and a version number, so a file written by a future format
/// is REFUSED with a clear error instead of being deserialized into something
/// plausible-looking. Postcard is not self-describing — without this, a
/// changed field order would decode silently and wrongly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SaveFile {
    magic: String,
    version: u32,
    facts: Vec<Fact>,
}

const MAGIC: &str = "lexi-memory";
const SAVE_VERSION: u32 = 7;

/// The most a single save file may occupy.
///
/// A memory is read in full at start-up and held in RAM for the session, so its
/// size is start-up latency and footprint directly. Twenty megabytes is roughly
/// a quarter of a million facts — far past anything a conversation produces —
/// and keeps a load imperceptible.
///
/// BOUNDED ON WRITE, not on read, following `lexi_test::store::Conversation`.
/// A file that grew past the cap and was then truncated at load time would make
/// the forgetting look like a corruption; deciding at save time makes it a
/// storage decision, reported to the user, at the moment it happens.
pub const MAX_SAVE_BYTES: usize = 20 * 1024 * 1024;

const TITLE: &str = "# Lexi — long-term memory";
const VERSION: &str = "<!-- lexi-memory v2 -->";
const HEADER: &str = "| Subject | Relation | Object | Confidence | Learned |";
const SEPARATOR: &str = "| --- | --- | --- | --- | --- |";
/// Stand-in for the column separator when it appears inside a value.
const PIPE_ESCAPE: &str = "\\|";
const NEWLINE_ESCAPE: &str = "\\n";

/// What a save actually did.
///
/// `dropped` is non-zero only when the memory did not fit [`MAX_SAVE_BYTES`].
/// Returned rather than logged so the caller decides how to say so — a library
/// that prints is a library you cannot embed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveReport {
    pub written: usize,
    pub dropped: usize,
}

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    /// The file is a save file, but not one this build can read.
    Format(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "memory store i/o error: {e}"),
            StoreError::Format(m) => write!(f, "memory store format error: {m}"),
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
fn load_markdown(text: &str) -> LongTermMemory {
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
    LongTermMemory::from_facts(facts.into_iter().map(migrate).collect())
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

/// Serialize, write to a temporary file, rename over the target.
///
/// The rename is what makes a save atomic on every platform this runs on: a
/// reader sees either the complete new file or the complete old one, never a
/// partial write. That guarantee replaces the Markdown format's ability to skip
/// a damaged row — a binary file has no rows to skip, so the protection has to
/// be that a damaged file never reaches the target path in the first place.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir)?;
        }
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Encode `facts` as a save file.
fn encode(facts: &[Fact], memory: &LongTermMemory) -> Result<Vec<u8>, StoreError> {
    let save = SaveFile {
        magic: MAGIC.to_string(),
        version: if memory.threads.values().any(|t| t.pending_handoff.is_some()) {
            SAVE_VERSION
        } else if !memory.threads.is_empty() {
            6
        } else if memory.lessons.names().next().is_some() {
            5
        } else {
            4
        },
        facts: facts.to_vec(),
    };
    // Keep the v1 prefix readable so we can check the version before decoding events.
    if save.version >= 6 {
        let version = save.version;
        let mut bytes = postcard::to_allocvec(&(
            save,
            &memory.episodes,
            &memory.checkpoint,
            &memory.agenda,
            &memory.lessons,
            &memory.threads,
        ))
        .map_err(|e| StoreError::Format(format!("could not encode: {e}")))?;
        if version == 7 {
            let pending: std::collections::BTreeMap<_, _> = memory.threads.iter()
                .filter_map(|(name, t)| Some((name, t.pending_handoff.as_ref()?))).collect();
            bytes.extend(postcard::to_allocvec(&pending)
                .map_err(|e| StoreError::Format(format!("could not encode question: {e}")))?);
        }
        return Ok(bytes);
    }
    if save.version == 4 {
        return postcard::to_allocvec(&(save, &memory.episodes, &memory.checkpoint, &memory.agenda))
            .map_err(|e| StoreError::Format(format!("could not encode: {e}")));
    }
    postcard::to_allocvec(&(save, &memory.episodes, &memory.checkpoint, &memory.agenda, &memory.lessons))
        .map_err(|e| StoreError::Format(format!("could not encode: {e}")))
}

/// Write the memory as a Postcard save file, within [`MAX_SAVE_BYTES`].
///
/// When the memory does not fit, facts are EVICTED rather than the save being
/// refused: refusing would lose the whole session, which is a far worse answer
/// to "your memory got large" than forgetting the least useful part of it.
///
/// What goes first is the least trustworthy and then the oldest — sort by
/// confidence ascending, `learned_at` ascending — so a directly asserted recent
/// fact outlives an old inference. The largest prefix that fits is found by
/// BINARY SEARCH over the sorted list, which costs log2(n) encodes rather than
/// re-encoding once per dropped fact.
pub fn save(memory: &LongTermMemory, path: impl AsRef<Path>) -> Result<SaveReport, StoreError> {
    let path = path.as_ref();
    let all = memory.facts();

    let bytes = encode(all, memory)?;
    if bytes.len() <= MAX_SAVE_BYTES {
        write_atomic(path, &bytes)?;
        return Ok(SaveReport { written: all.len(), dropped: 0 });
    }

    // Most valuable last, so a prefix of `keep` is what we drop from the front.
    let mut keep: Vec<Fact> = all.to_vec();
    keep.sort_by(|a, b| {
        a.confidence
            .partial_cmp(&b.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.learned_at.cmp(&b.learned_at))
    });

    // Largest suffix (the most valuable n facts) that still fits.
    let (mut lo, mut hi) = (0usize, keep.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate = &keep[keep.len() - mid..];
        if encode(candidate, memory)?.len() <= MAX_SAVE_BYTES {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let kept = &keep[keep.len() - lo..];
    let bytes = encode(kept, memory)?;
    if bytes.len() > MAX_SAVE_BYTES {
        return Err(StoreError::Format("event history exceeds save limit".into()));
    }
    write_atomic(path, &bytes)?;
    Ok(SaveReport { written: kept.len(), dropped: all.len() - kept.len() })
}

/// Read a memory file, whatever format it is in.
///
/// Tries the save file first and falls back to the Markdown/TSV table, so an
/// existing `lexi_memory.md` keeps working and is rewritten as a save file on
/// the next exit. The sniff is the MAGIC string rather than the extension,
/// because a file's name is not evidence about its contents — a memory copied
/// to a new path must still load.
pub fn load(path: impl AsRef<Path>) -> Result<LongTermMemory, StoreError> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(LongTermMemory::new());
    }
    let bytes = fs::read(path)?;

    if let Ok((save, tail)) = postcard::take_from_bytes::<SaveFile>(&bytes) {
        if save.magic == MAGIC {
            if save.version > SAVE_VERSION {
                return Err(StoreError::Format(format!(
                    "save file is version {} but this build reads {SAVE_VERSION}",
                    save.version
                )));
            }
            let mut memory = LongTermMemory::from_facts(
                save.facts.into_iter().map(migrate).collect(),
            );
            if save.version >= 2 {
                let (events, rest) = postcard::take_from_bytes(tail)
                    .map_err(|e| StoreError::Format(format!("invalid events: {e}")))?;
                memory.episodes = events;
                if save.version >= 3 {
                    let (checkpoint, tail) = postcard::take_from_bytes(rest)
                        .map_err(|e| StoreError::Format(format!("invalid conversation: {e}")))?;
                    memory.checkpoint = checkpoint;
                    if save.version >= 4 {
                        let (agenda, rest) = postcard::take_from_bytes(tail)
                            .map_err(|e| StoreError::Format(format!("invalid agenda: {e}")))?;
                        memory.agenda = agenda;
                        if save.version >= 5 {
                            let (lessons, tail) = postcard::take_from_bytes(rest)
                                .map_err(|e| StoreError::Format(format!("invalid lessons: {e}")))?;
                            memory.lessons = lessons;
                            if save.version >= 6 {
                                let (threads, rest) = postcard::take_from_bytes(tail).map_err(|e| {
                                    StoreError::Format(format!("invalid threads: {e}"))
                                })?;
                                memory.threads = threads;
                                if save.version == 7 {
                                    let pending: std::collections::BTreeMap<String, String> =
                                        postcard::from_bytes(rest).map_err(|e| StoreError::Format(format!("invalid pending questions: {e}")))?;
                                    for (name, question) in pending {
                                        let thread = memory.threads.get_mut(&name).ok_or_else(|| StoreError::Format("missing question thread".into()))?;
                                        thread.pending_handoff = Some(question);
                                    }
                                }
                                if memory.threads.len() > 4
                                    || memory.threads.iter().any(|(name, t)| {
                                        name == "main"
                                            || lexicon_dialogos::side_topic(&format!(
                                                "switch to thread {name}"
                                            ))
                                            .is_none()
                                            || !t.valid()
                                    })
                                {
                                    return Err(StoreError::Format("invalid saved thread".into()));
                                }
                            }
                            if !memory.lessons.valid() {
                                return Err(StoreError::Format("invalid lesson data".into()));
                            }
                        }
                        if !memory.agenda.valid() {
                            return Err(StoreError::Format("invalid plan".into()));
                        }
                    }
                    if !memory.checkpoint.valid(memory.event_count()) {
                        return Err(StoreError::Format("invalid conversation reference".into()));
                    }
                }
                if memory.episodes.len() > 32 {
                    return Err(StoreError::Format("too many events".into()));
                }
            }
            return Ok(memory);
        }
    }

    // Not a save file: the legacy Markdown table (or the v1 TSV before it).
    // Lossy UTF-8 rather than a hard error, so one bad byte cannot cost the
    // whole memory — the row-level robustness note still applies on this path.
    Ok(load_markdown(&String::from_utf8_lossy(&bytes)))
}

/// Write the memory as the human-readable Markdown table.
///
/// An EXPORT, not the save path. The table was the original format and was
/// chosen so a memory could be read, diffed and hand-corrected; that is still
/// worth having, and `load` still reads it, so a memory can be dumped, edited
/// by hand and loaded straight back.
pub fn save_markdown(memory: &LongTermMemory, path: impl AsRef<Path>) -> Result<(), StoreError> {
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

    write_atomic(path, text.as_bytes())?;
    Ok(())
}
