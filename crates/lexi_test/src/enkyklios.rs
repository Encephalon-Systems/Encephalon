//! Generic Lexi ↔ Enkyklios bridge.
//!
//! This module deliberately knows nothing about zoology, chemistry, history,
//! or any other knowledge pack. Enkyklios owns discovery and Prolog loading;
//! Lexi Test only asks the resulting knowledge base questions.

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
        if let Some(found) = knowledge_dir_under(&base) {
            return Some(found);
        }
    }

    None
}

/// Look for a knowledge root at `base`, then inside any workspace member.
///
/// The sibling-crate sweep is what makes an unaided run work: the pack ships
/// inside the `lexicon_enkyklios` crate, so `<repo>/knowledge` — the only place
/// the old code looked — does not and never did exist. The sweep is a glob over
/// `crates/*/knowledge` rather than a hard-coded crate name, so moving the pack
/// to another member needs no change here.
fn knowledge_dir_under(base: &std::path::Path) -> Option<std::path::PathBuf> {
    let direct = base.join("knowledge");
    if has_entrypoint(&direct) {
        return Some(direct);
    }

    let members = base.join("crates");
    let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(&members)
        .ok()?
        .filter_map(|entry| {
            let candidate = entry.ok()?.path().join("knowledge");
            has_entrypoint(&candidate).then_some(candidate)
        })
        .collect();
    // read_dir order is not defined; a discovery that varies run to run would
    // make "which pack answered" unreproducible.
    found.sort();
    found.into_iter().next()
}

/// Delegated to Enkyklios so the definition of "an entrypoint" lives in one
/// place. Testing for `main.pl` here separately is what broke discovery when
/// the pack gained a `zoology/` subdirectory.
fn has_entrypoint(dir: &std::path::Path) -> bool {
    lexicon_enkyklios::holds_knowledge_pack(dir)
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
        source: crate::tools::Source::Knowledge,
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

    /// Loading is not extracting. This asks for a FACT and checks the value,
    /// because a knowledge base that loads 399 predicates and answers nothing
    /// passes every test above while being useless.
    #[test]
    fn a_fact_can_actually_be_pulled_out() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../lexicon_enkyklios/knowledge");
        if !root.is_dir() {
            return;
        }
        let mut kb = engine(&root).expect("knowledge directory should load");
        let answer = query(&mut kb, "weight_kg(lion, W).").expect("lion should have a weight");
        assert_eq!(answer, "W=190");
    }

    /// Discovery must work with nothing configured — an unaided `lexi_test`
    /// run printed "Enkyklios: unavailable" because the only paths searched
    /// were `<base>/knowledge`, and the pack ships inside a sibling crate.
    #[test]
    fn the_knowledge_pack_is_found_without_being_told_where_it_is() {
        if std::env::var_os("LEXI_ENKYKLIOS").is_some() {
            return; // the override is authoritative; it is not what this tests
        }
        let found = discover_knowledge_dir();
        assert!(
            found.is_some(),
            "the pack ships in-tree, so an unaided run must find it"
        );
        assert!(lexicon_enkyklios::holds_knowledge_pack(&found.unwrap()));
    }
}
