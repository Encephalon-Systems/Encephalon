//! Knowledge base management.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use scryer_prolog::Term;

use crate::error::{Error, Result};
use crate::prolog::PrologEngine;

/// The main knowledge base interface.
///
/// Not `Send`/`Sync` — see the note in `prolog.rs`. If Lexi needs to
/// call into this from multiple threads or an async context, give one
/// thread ownership of the `KnowledgeBase` and talk to it over a
/// channel, rather than trying to share it directly.
pub struct KnowledgeBase {
    engine: PrologEngine,
    knowledge_dir: PathBuf,
    predicates: Vec<PredicateSignature>,
}

/// A predicate this knowledge base was built from — discovered by scanning
/// the loaded `.pl` source text, not hand-maintained. Consulting a new file
/// (a new domain, not just new zoology facts) contributes its predicates
/// automatically; nothing in this crate or its callers needs to know their
/// names in advance.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PredicateSignature {
    pub name: String,
    pub arity: usize,
}

impl KnowledgeBase {
    /// Builds a knowledge base from an explicit runtime directory.
    ///
    /// The directory must contain `main.pl` or `load.pl`. The selected
    /// entrypoint owns the internal `use_module/1` graph, so Rust does not
    /// need to know which domain files exist or how they are organized.
    pub fn from_directory<P: AsRef<Path>>(dir: P) -> Result<Self> {
        let dir = dir.as_ref();
        if !dir.is_dir() {
            return Err(Error::KnowledgeDirNotFound(format!(
                "not a directory: {}",
                dir.display()
            )));
        }

        // Resolve to an absolute path BEFORE anything installs a `CwdGuard`.
        // The guard moves the whole process, so a relative `dir` would from
        // then on resolve against the pack directory rather than the caller's
        // — which silently turned `from_directory("crates/.../zoology")` into
        // "no entrypoint found" while the absolute twin loaded 399 predicates.
        let dir = std::fs::canonicalize(dir).map_err(|e| Error::PrologLoad {
            path: dir.to_path_buf(),
            source: Box::new(e),
        })?;

        // A knowledge pack owns its loader. Rust only discovers the loader's
        // conventional filename; it never names a domain file such as
        // zoology/animals.pl. This lets a pack rearrange its internal files
        // without requiring a Lexi rebuild.
        let packs = find_packs(&dir)?;

        let mut engine = PrologEngine::new();
        let mut predicates = Vec::new();
        for pack in &packs {
            let source =
                std::fs::read_to_string(&pack.entrypoint).map_err(|e| Error::PrologLoad {
                    path: pack.entrypoint.clone(),
                    source: Box::new(e),
                })?;
            predicates.extend(scan_predicates(&source));

            // Scryer resolves `use_module/1` against the process CWD, not
            // against the loading file, so each pack is consulted from inside
            // its own directory. Scoped so the guard is dropped — and the CWD
            // restored — before the next pack moves it again.
            {
                let _cwd_guard = CwdGuard::change_to(&pack.dir)?;
                engine.consult_module_str(&pack.module, source);
            }
        }

        // The entrypoint normally imports the rest of the pack. Predicate
        // discovery therefore also scans every Prolog source in the pack so
        // callers can introspect what is available even when an imported file
        // is not mentioned directly in the entrypoint source.
        for path in discover_prolog_files(&dir)? {
            if packs.iter().any(|p| p.entrypoint == path) {
                continue;
            }
            let source = std::fs::read_to_string(&path).map_err(|e| Error::PrologLoad {
                path: path.clone(),
                source: Box::new(e),
            })?;
            predicates.extend(scan_predicates(&source));
        }

        predicates.sort();
        predicates.dedup();

        Ok(Self {
            engine,
            knowledge_dir: dir.to_path_buf(),
            predicates,
        })
    }

    /// Rebuilds the knowledge base from scratch (fresh `Machine`,
    /// re-consult every file). Cheaper than it sounds — the old
    /// version paid for a new subprocess spawn here too.
    pub fn reload(&mut self) -> Result<()> {
        let fresh = Self::from_directory(&self.knowledge_dir)?;
        *self = fresh;
        Ok(())
    }

    /// Runs a query and returns every solution's variable bindings as
    /// `Term`s. Use `crate::prolog::term_to_display` (or match on the
    /// `Term` variants directly) to turn these into whatever shape
    /// Lexi's language model actually wants.
    pub fn query_all(&mut self, query: &str) -> Result<Vec<HashMap<String, Term>>> {
        self.engine.query_all(query)
    }

    /// Checks whether a query has at least one solution.
    pub fn query_succeeds(&mut self, query: &str) -> Result<bool> {
        self.engine.query_succeeds(query)
    }

    pub fn knowledge_dir(&self) -> &Path {
        &self.knowledge_dir
    }

    /// The predicates this knowledge base knows about, discovered from the
    /// loaded source rather than hand-maintained. A caller building
    /// question-answering on top of this (like `lexi_test`'s consult
    /// bridge) can use this to figure out what SHAPES of question the
    /// knowledge base can answer, without needing a Rust-side list of
    /// predicate names that has to be kept in sync with the `.pl` files by
    /// hand.
    pub fn predicates(&self) -> &[PredicateSignature] {
        &self.predicates
    }

    pub fn version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
}

/// Would `from_directory` find something to load here?
///
/// Exported so a caller searching the filesystem for a knowledge root (such as
/// `lexi_test`'s discovery) tests the SAME rule this module loads by, rather
/// than keeping its own copy of "an entrypoint is main.pl or load.pl" that
/// drifts the next time the packs are rearranged. That drift is exactly what
/// left discovery looking for a top-level `main.pl` after one moved into a
/// `zoology/` subdirectory.
pub fn holds_knowledge_pack(dir: &Path) -> bool {
    dir.is_dir() && find_packs(dir).is_ok_and(|packs| !packs.is_empty())
}

/// One loadable knowledge pack: a directory owning a Prolog entrypoint.
struct Pack {
    /// Module name to consult under. Derived from the directory, so two packs
    /// in one root cannot collide.
    module: String,
    /// The pack's own directory — the CWD its `use_module/1` paths need.
    dir: PathBuf,
    entrypoint: PathBuf,
}

/// Find the pack's conventional entrypoint without knowing its domain.
/// `main.pl` is preferred because `load.pl` may contain CLI initialization;
/// `load.pl` remains a valid fallback for packs that use it as their only
/// entrypoint.
fn find_entrypoint(dir: &Path) -> Option<PathBuf> {
    ["main.pl", "load.pl"]
        .into_iter()
        .map(|name| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Resolve a knowledge root to the packs it holds.
///
/// A directory owning an entrypoint IS a pack. Otherwise the root is treated
/// as a container and its immediate subdirectories are checked — which is what
/// lets `knowledge/` work once its contents moved into `knowledge/zoology/`,
/// and what lets a second domain be dropped in beside zoology without a Rust
/// change. Deliberately ONE level deep: descending arbitrarily would start
/// executing unrelated Prolog trees that merely happen to sit under the root.
fn find_packs(dir: &Path) -> Result<Vec<Pack>> {
    if let Some(entrypoint) = find_entrypoint(dir) {
        return Ok(vec![Pack {
            module: module_name(dir),
            dir: dir.to_path_buf(),
            entrypoint,
        }]);
    }

    let mut packs = Vec::new();
    let entries = std::fs::read_dir(dir).map_err(|e| Error::PrologLoad {
        path: dir.to_path_buf(),
        source: Box::new(e),
    })?;
    for entry in entries {
        let path = entry
            .map_err(|e| Error::PrologLoad {
                path: dir.to_path_buf(),
                source: Box::new(e),
            })?
            .path();
        if path.is_dir() {
            if let Some(entrypoint) = find_entrypoint(&path) {
                packs.push(Pack {
                    module: module_name(&path),
                    dir: path,
                    entrypoint,
                });
            }
        }
    }
    // Deterministic load order: a pack's facts must not depend on read_dir.
    packs.sort_by(|a, b| a.entrypoint.cmp(&b.entrypoint));

    if packs.is_empty() {
        return Err(Error::KnowledgeDirNotFound(format!(
            "no main.pl or load.pl entrypoint found in {} or its subdirectories",
            dir.display()
        )));
    }
    Ok(packs)
}

/// A Prolog-atom-safe module name derived from the pack directory.
fn module_name(dir: &Path) -> String {
    let raw = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("enkyklios");
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    if cleaned.starts_with(|c: char| c.is_ascii_lowercase()) {
        cleaned
    } else {
        format!("pack_{cleaned}")
    }
}

/// Recursively discover Prolog source files for introspection. Loading remains
/// controlled by the pack's entrypoint, so merely adding a `.pl` file does not
/// unexpectedly execute a second, unrelated knowledge tree.
fn discover_prolog_files(dir: &Path) -> Result<Vec<PathBuf>> {
    fn visit(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        let entries = std::fs::read_dir(dir).map_err(|e| Error::PrologLoad {
            path: dir.to_path_buf(),
            source: Box::new(e),
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| Error::PrologLoad {
                path: dir.to_path_buf(),
                source: Box::new(e),
            })?;
            let path = entry.path();
            if path.is_dir() {
                visit(&path, out)?;
            } else if path.extension().and_then(|e| e.to_str()) == Some("pl") {
                out.push(path);
            }
        }
        Ok(())
    }

    let mut files = Vec::new();
    visit(dir, &mut files)?;
    files.sort();
    Ok(files)
}

/// Temporarily changes the process's current working directory,
/// restoring the previous one on drop (including on early return via
/// `?` during consulting).
///
/// Caveat: `std::env::current_dir`/`set_current_dir` are process-wide,
/// not per-thread. If anything else in the process reads or writes
/// relative paths concurrently while this guard is alive, you have a
/// race. Given `Machine` is already `!Send`/`!Sync` and needs to live
/// on one dedicated thread/task (see the note in prolog.rs), that's
/// usually fine in practice — just don't spawn other filesystem work
/// on other threads during `KnowledgeBase::from_directory`/`reload`.
struct CwdGuard {
    previous: PathBuf,
}

impl CwdGuard {
    fn change_to(dir: &Path) -> Result<Self> {
        let previous = std::env::current_dir().map_err(|e| Error::PrologLoad {
            path: dir.to_path_buf(),
            source: Box::new(e),
        })?;
        std::env::set_current_dir(dir).map_err(|e| Error::PrologLoad {
            path: dir.to_path_buf(),
            source: Box::new(e),
        })?;
        Ok(Self { previous })
    }
}

impl Drop for CwdGuard {
    fn drop(&mut self) {
        // Best-effort: if this fails there's nothing more useful to do
        // than log it, and Drop can't return a Result.
        if let Err(e) = std::env::set_current_dir(&self.previous) {
            eprintln!(
                "warning: failed to restore working directory to {}: {e}",
                self.previous.display()
            );
        }
    }
}

/// Scans Prolog source text for clause heads and returns the distinct
/// (name, arity) pairs defined in it.
///
/// This is a heuristic, not a parser — good enough to build a list of
/// question shapes to try, not good enough to be a Prolog reader. If it
/// ever misparses a real file, the failure mode is a missed or bogus
/// predicate signature, never a wrong fact: query execution always goes
/// through the real Prolog engine, this only decides what to try asking it.
///
/// Known blind spots, each accepted rather than fixed because a real
/// tokenizer is a lot of machinery for a "what questions might work" hint:
///   - a directive (`:- ...`) is skipped, since it doesn't define a
///     predicate;
///   - a `%` or `/* */` inside a quoted atom or string is treated as a real
///     comment marker (stripped first, before clause-splitting);
///   - a clause head that isn't a plain lowercase-atom functor (a DCG rule,
///     an operator-defined head, a quoted atom) is skipped rather than
///     guessed at.
fn scan_predicates(source: &str) -> Vec<PredicateSignature> {
    let stripped = strip_comments(source);
    let mut found = std::collections::BTreeSet::new();

    for clause in split_clauses(&stripped) {
        let clause = clause.trim();
        if clause.is_empty() || clause.starts_with(":-") {
            continue; // a directive, not a fact/rule definition
        }
        let head = clause.split(":-").next().unwrap_or(clause).trim();
        if let Some(sig) = parse_head(head) {
            found.insert(sig);
        }
    }
    found.into_iter().collect()
}

/// Strips `% ...` line comments and `/* ... */` block comments.
fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            for c2 in chars.by_ref() {
                if c2 == '\n' {
                    out.push('\n');
                    break;
                }
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut prev = ' ';
            for c2 in chars.by_ref() {
                if prev == '*' && c2 == '/' {
                    break;
                }
                prev = c2;
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// Splits on a `.` followed by whitespace or end of input — Prolog's own
/// end-of-clause rule, which is also why `3.14` does not get split (no
/// layout follows that `.`).
fn split_clauses(source: &str) -> Vec<&str> {
    let mut clauses = Vec::new();
    let bytes = source.as_bytes();
    let mut start = 0;
    for i in 0..bytes.len() {
        if bytes[i] == b'.' && bytes.get(i + 1).is_none_or(|b| b.is_ascii_whitespace()) {
            clauses.push(&source[start..i]);
            start = i + 1;
        }
    }
    if start < source.len() {
        clauses.push(&source[start..]);
    }
    clauses
}

/// Parses a clause head into a signature. `name(a, b, c)` -> arity 3; a
/// bare atom -> arity 0. `None` for anything that doesn't start with a
/// lowercase-atom-shaped token.
fn parse_head(head: &str) -> Option<PredicateSignature> {
    let head = head.trim();
    let mut chars = head.char_indices();
    let (_, first) = chars.next()?;
    if !first.is_ascii_lowercase() {
        return None;
    }
    let mut end = head.len();
    for (i, c) in chars {
        if !(c.is_alphanumeric() || c == '_') {
            end = i;
            break;
        }
    }
    let name = head[..end].to_string();
    let rest = head[end..].trim();
    if !rest.starts_with('(') {
        return Some(PredicateSignature { name, arity: 0 });
    }
    let mut depth = 0i32;
    let mut arity = 0usize;
    for c in rest.chars() {
        match c {
            '(' => {
                if depth == 0 {
                    arity = 1;
                }
                depth += 1;
            }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            ',' if depth == 1 => arity += 1,
            _ => {}
        }
    }
    Some(PredicateSignature { name, arity })
}

#[cfg(test)]
mod loading_tests {
    use super::*;

    fn knowledge_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge")
    }

    /// `from_directory` moves the PROCESS working directory, and Rust runs
    /// tests in parallel, so two loads racing produce a failure that has
    /// nothing to do with what either test asserts. Observed as exactly that:
    /// a run where one of these failed and the next passed unchanged.
    /// Poisoning is ignored — a panic in one test must not cascade.
    static LOADING: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn serialized() -> std::sync::MutexGuard<'static, ()> {
        LOADING.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Every way of naming the same pack must load the same pack.
    ///
    /// Deliberately ONE test rather than four: `from_directory` moves the
    /// process CWD, and Rust runs tests in parallel, so four of these could
    /// race on the working directory and fail for a reason that has nothing to
    /// do with what they assert.
    #[test]
    fn a_pack_loads_by_any_name_it_can_be_given() {
        let _serial = serialized();
        let root = knowledge_root();
        if !root.is_dir() {
            return; // the pack is optional; nothing to assert
        }
        let relative = Path::new(env!("CARGO_MANIFEST_DIR"))
            .file_name()
            .map(|crate_dir| Path::new("..").join(crate_dir).join("knowledge"))
            .expect("manifest dir has a name");

        // The ROOT holds no entrypoint of its own — it must reach the pack in
        // its subdirectory, which is what broke when zoology/ was introduced.
        let by_root = KnowledgeBase::from_directory(&root).expect("pack root should load");
        // The pack directory itself.
        let by_pack =
            KnowledgeBase::from_directory(root.join("zoology")).expect("pack dir should load");
        // A RELATIVE path: resolved before the CWD guard moves the process, or
        // it would resolve against the pack directory and find nothing.
        let by_relative =
            KnowledgeBase::from_directory(&relative).expect("a relative path should load");

        assert_eq!(by_root.predicates(), by_pack.predicates());
        assert_eq!(by_root.predicates(), by_relative.predicates());
        assert!(!by_root.predicates().is_empty());
    }

    /// A root may hold SEVERAL packs, and adding one must need no Rust change.
    /// That is the whole point of discovering the entrypoint rather than
    /// naming domain files: a chemistry pack drops in beside zoology and both
    /// answer from one machine.
    #[test]
    fn a_second_domain_needs_no_rust_change() {
        let _serial = serialized();
        let root = tempfile::tempdir().expect("tempdir");
        for (pack, facts) in [
            ("zoology", "weight_kg(lion, 190).\n"),
            ("chemistry", "element_number(hydrogen, 1).\n"),
        ] {
            let dir = root.path().join(pack);
            std::fs::create_dir(&dir).expect("pack dir");
            std::fs::write(dir.join("main.pl"), facts).expect("facts");
        }

        let mut kb = KnowledgeBase::from_directory(root.path()).expect("both packs should load");
        assert!(
            kb.query_succeeds("weight_kg(lion, 190).").expect("query"),
            "the first pack must answer"
        );
        assert!(
            kb.query_succeeds("element_number(hydrogen, 1).").expect("query"),
            "the second pack must answer from the same machine"
        );
    }

    #[test]
    fn a_directory_with_no_prolog_anywhere_is_still_an_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir(dir.path().join("empty_subdir")).expect("subdir");
        assert!(KnowledgeBase::from_directory(dir.path()).is_err());
        assert!(!holds_knowledge_pack(dir.path()));
    }

    #[test]
    fn a_module_name_is_always_a_usable_atom() {
        assert_eq!(module_name(Path::new("/k/zoology")), "zoology");
        assert_eq!(module_name(Path::new("/k/Marine Biology")), "marine_biology");
        // A leading non-lowercase character cannot open a Prolog atom.
        assert_eq!(module_name(Path::new("/k/2024facts")), "pack_2024facts");
    }
}

#[cfg(test)]
mod predicate_scan_tests {
    use super::*;

    #[test]
    fn facts_and_rules_are_found_with_correct_arity() {
        let src = "mammal(lion).\nweight_kg(lion, 190).\ndangerous_to_humans(X, true) :- mammal(X), carnivore(X).\n";
        let sigs = scan_predicates(src);
        assert!(sigs.contains(&PredicateSignature { name: "mammal".into(), arity: 1 }));
        assert!(sigs.contains(&PredicateSignature { name: "weight_kg".into(), arity: 2 }));
        assert!(sigs.contains(&PredicateSignature { name: "dangerous_to_humans".into(), arity: 2 }));
    }

    #[test]
    fn directives_do_not_count_as_predicates() {
        let src = ":- use_module(library(lists)).\nmammal(lion).\n";
        let sigs = scan_predicates(src);
        assert_eq!(sigs, vec![PredicateSignature { name: "mammal".into(), arity: 1 }]);
    }

    #[test]
    fn a_float_does_not_get_mistaken_for_a_clause_boundary() {
        let src = "weight_kg(lion, 190.5).\n";
        let sigs = scan_predicates(src);
        assert_eq!(sigs, vec![PredicateSignature { name: "weight_kg".into(), arity: 2 }]);
    }

    #[test]
    fn comments_do_not_contribute_phantom_predicates() {
        let src = "% mammal(fake).\n/* also_fake(x). */\nmammal(lion).\n";
        let sigs = scan_predicates(src);
        assert_eq!(sigs, vec![PredicateSignature { name: "mammal".into(), arity: 1 }]);
    }

    #[test]
    fn arity_zero_facts_are_recorded() {
        let src = "extinction_event.\n";
        assert_eq!(
            scan_predicates(src),
            vec![PredicateSignature { name: "extinction_event".into(), arity: 0 }]
        );
    }
}