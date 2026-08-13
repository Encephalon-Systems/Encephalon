//! Generic Lexi ↔ Enkyklios bridge.
//!
//! This module deliberately knows nothing about zoology, chemistry, history,
//! or any other knowledge pack. Enkyklios owns discovery and Prolog loading;
//! Lexi Bert only asks the resulting knowledge base questions.

pub use lexicon_enkyklios::{KnowledgeBase, PredicateSignature};
use lexicon_enkyklios::term_to_display;

use crate::tools::{Consulted, Kind};
use std::path::Path;

/// Build Enkyklios from a runtime-selected knowledge directory.
///
/// `path` may point at the root of a knowledge pack or a directory containing
/// multiple packs. The Enkyklios library decides which Prolog entrypoint to
/// load. Rust never names `main.pl`, `load.pl`, or a domain-specific file.
pub fn engine<P: AsRef<Path>>(path: P) -> Option<KnowledgeBase> {
    match KnowledgeBase::from_directory(path.as_ref()) {
        Ok(kb) => Some(kb),
        Err(e) => {
            eprintln!("lexicon_enkyklios unavailable: {e}");
            None
        }
    }
}

/// Discover a knowledge root without knowing its domain or individual files.
/// `LEXI_ENKYKLIOS` is authoritative; otherwise a few repository-relative
/// `knowledge/` locations are checked for the conventional `main.pl` or
/// `load.pl` entrypoint.
pub fn discover_knowledge_dir() -> Option<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("LEXI_ENKYKLIOS") {
        let path = std::path::PathBuf::from(path);
        return path.is_dir().then_some(path);
    }

    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let cwd = std::env::current_dir().ok()?;
    let mut bases = vec![cwd, manifest.to_path_buf()];
    let mut cursor = manifest.to_path_buf();
    for _ in 0..4 {
        if let Some(parent) = cursor.parent() {
            cursor = parent.to_path_buf();
            bases.push(cursor.clone());
        } else {
            break;
        }
    }

    for base in bases {
        for candidate in [base.join("knowledge"), base.join("crates").join("knowledge")] {
            if candidate.is_dir() && has_entrypoint(&candidate) {
                return Some(candidate);
            }
        }
    }

    None
}

fn has_entrypoint(dir: &std::path::Path) -> bool {
    dir.join("main.pl").is_file() || dir.join("load.pl").is_file()
}

/// Query Enkyklios using a raw Prolog query.
///
/// This is intentionally exposed at the bridge boundary so future Lexi
/// components can compile natural language into an intermediate Prolog query
/// without adding knowledge-specific Rust code.
pub fn query(kb: &mut KnowledgeBase, prolog: &str) -> Option<String> {
    let bindings = kb.query_all(prolog).ok()?;
    let first = bindings.first()?;
    if first.is_empty() {
        return Some("true".to_owned());
    }
    Some(
        first
            .iter()
            .map(|(name, term)| format!("{name}={}", term_to_display(term)))
            .collect::<Vec<_>>()
            .join(", "),
    )
}

/// Ask Enkyklios for an answer to an already-compiled query.
///
/// The query compiler belongs above this layer. This function only turns a
/// successful Prolog result into a grounding fact for the language model.
pub fn consult_query(kb: &mut KnowledgeBase, prolog: &str) -> Option<Consulted> {
    query(kb, prolog).map(|answer| Consulted {
        kind: Kind::LookedUp,
        answer: format!("Enkyklios: {answer}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_the_runtime_knowledge_directory() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../lexicon_enkyklios/knowledge");
        if root.is_dir() {
            let kb = engine(&root).expect("knowledge directory should load");
            assert!(!kb.predicates().is_empty());
        }
    }
}
