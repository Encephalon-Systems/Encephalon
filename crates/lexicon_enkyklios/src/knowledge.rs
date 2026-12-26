//! Knowledge base management.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use scryer_prolog::Term;

use crate::error::{Error, Result};
use crate::prolog::PrologEngine;

/// A projection of trusted packs for lexical lookups. Accept only simple,
/// single-line binary facts with an atom subject and an atom or integer value.
/// Consult each predicate on demand, without executing pack front ends or
/// changing the process working directory.
pub struct NounFacts {
    pending: std::collections::BTreeMap<String, String>,
    subjects: std::collections::HashSet<(String, String)>,
    engine: Option<PrologEngine>,
}

impl NounFacts {
    pub fn load(root: &Path, properties: &[&str]) -> Result<Self> {
        let mut groups = std::collections::BTreeMap::<String, String>::new();
        let mut subjects = std::collections::HashSet::new();
        for pack in find_packs(root)? {
            for path in discover_prolog_files(&pack.dir)? {
                let text = std::fs::read_to_string(&path).map_err(|e| Error::PrologLoad {
                    path,
                    source: Box::new(e),
                })?;
                for line in text.lines().map(str::trim) {
                    let Some((pred, args)) =
                        line.strip_suffix(").").and_then(|s| s.split_once('('))
                    else {
                        continue;
                    };
                    if !properties.contains(&pred) {
                        continue;
                    }
                    let Some((noun, value)) = args.split_once(',') else {
                        continue;
                    };
                    let value = value.trim();
                    let atom = |s: &str| {
                        s.starts_with(|c: char| c.is_ascii_lowercase())
                            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    };
                    let quoted = value
                        .strip_prefix('\'')
                        .and_then(|s| s.strip_suffix('\''))
                        .is_some_and(|s| !s.contains(['\'', '\\']));
                    if !atom(pred)
                        || !atom(noun)
                        || !(atom(value) || quoted || value.parse::<u32>().is_ok())
                    {
                        continue;
                    }
                    subjects.insert((pred.to_owned(), noun.to_owned()));
                    let group = groups.entry(pred.to_owned()).or_default();
                    group.push_str(line);
                    group.push('\n');
                }
            }
        }
        Ok(Self {
            pending: groups,
            subjects,
            engine: None,
        })
    }

    pub fn values(&mut self, predicate: &str, noun: &str) -> Result<Vec<Term>> {
        // Only interpolate validated identifiers found in the packs. Misses
        // (e.g. ordinary dictionary requests) never start a Prolog machine.
        if !self
            .subjects
            .contains(&(predicate.to_owned(), noun.to_owned()))
        {
            return Ok(Vec::new());
        }
        // Consult each relation once, keeping clauses from every contributing
        // pack together. Separate source names preserve earlier consultations.
        let db = self.engine.get_or_insert_with(PrologEngine::new);
        if let Some(source) = self.pending.remove(predicate) {
            db.consult_module_str(&format!("noun_facts_{predicate}"), source)?;
        }
        Ok(db
            .query_all(format!("{predicate}({noun},Value)."))?
            .into_iter()
            .filter_map(|mut row| row.remove("Value"))
            .collect())
    }
}

/// The main knowledge base interface.
///
/// Not `Send`/`Sync` — see the note in `prolog.rs`. If Lexi needs to
/// call into this from multiple threads or an async context, give one
/// thread ownership of the `KnowledgeBase` and talk to it over a
/// channel, rather than trying to share it directly.
pub struct KnowledgeBase {
    engine: PrologEngine,
    knowledge_dir: PathBuf,
    /// Everything the source scan found, interface predicates included.
    all_predicates: Vec<PredicateSignature>,
    /// The subset that describes rather than does — see [`KnowledgeBase::predicates`].
    predicates: Vec<PredicateSignature>,
    /// The packs that were loaded, in load order.
    packs: Vec<PackInfo>,
    /// Predicates defined by more than one pack — see [`KnowledgeBase::shared_predicates`].
    shared: Vec<SharedPredicate>,
}

/// One knowledge pack that was loaded, as a caller sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackInfo {
    /// The Prolog module name it was consulted under, derived from its directory.
    pub name: String,
    /// The pack's own directory.
    pub dir: PathBuf,
    /// How many distinct predicates its sources define.
    pub predicate_count: usize,
}

/// A predicate name defined by more than one pack.
///
/// **The pack boundary is not a namespace boundary.** Each pack is consulted
/// under its own Prolog module name, which looks like isolation — but callers
/// query with a bare goal naming no module, so every pack's clauses land in one
/// flat space. Measured in `examples/probe_pack_isolation.rs`.
///
/// That is usually harmless and occasionally additive on purpose: zoology and
/// anatomy both have a `common_name/2`, and one predicate answering for both is
/// the correct behaviour. It is a DEFECT when the clauses do not accumulate,
/// because Scryer then REPLACES the earlier pack's with the later one's —
/// silently, with no warning a caller can see, and the loser is whichever pack
/// sorts first by path. `guarded` is that distinction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedPredicate {
    pub signature: PredicateSignature,
    /// The packs defining clauses for it, in load order.
    pub packs: Vec<String>,
    /// Will every defining pack's clauses actually survive loading?
    ///
    /// TWO conditions, both measured rather than assumed
    /// (`examples/probe_collision_matrix.rs`):
    ///
    /// | clauses live in    | multifile | no multifile |
    /// |--------------------|-----------|--------------|
    /// | the entrypoint     | LOST      | LOST         |
    /// | a use_module'd file| additive  | LOST         |
    ///
    /// So `multifile` alone is not enough. The entrypoint is consulted under a
    /// per-pack Prolog MODULE name, and a predicate defined inside a module
    /// does not accumulate with another pack's however it is declared; only
    /// clauses arriving through the pack's own `use_module/1` do. Both shipped
    /// packs put their facts in imported files and their entrypoint holds only
    /// the front end, which is why `common_name/2` is additive across them.
    ///
    /// When false, all but the last-loaded pack's clauses are discarded during
    /// loading. A caller that cares about correctness should treat that as a
    /// load error in its own right: the facts are gone before any query runs,
    /// so nothing downstream can detect it.
    pub guarded: bool,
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
        let mut clauses = Vec::new();
        let mut pack_infos = Vec::new();
        // What each pack DEFINES, WHERE, and what it DECLARES multifile. Kept
        // apart per pack so a name defined by two of them can be recognised as
        // such — pooling the scan (as this used to) makes a collision
        // indistinguishable from one pack mentioning a predicate twice.
        let mut scans: Vec<PackScan> = Vec::new();

        for pack in &packs {
            let source =
                std::fs::read_to_string(&pack.entrypoint).map_err(|e| Error::PrologLoad {
                    path: pack.entrypoint.clone(),
                    source: Box::new(e),
                })?;

            // Scryer resolves `use_module/1` against the process CWD, not
            // against the loading file, so each pack is consulted from inside
            // its own directory. Scoped so the guard is dropped — and the CWD
            // restored — before the next pack moves it again.
            // Every file of the pack is read before any of it runs: the
            // entrypoint's imports are loaded by Scryer itself, past the
            // check on consult_module_str.
            for path in discover_prolog_files(&pack.dir)? {
                let text = std::fs::read_to_string(&path).map_err(|e| Error::PrologLoad {
                    path: path.clone(),
                    source: Box::new(e),
                })?;
                crate::prolog::guard(&text).map_err(|e| Error::PrologLoad {
                    path: path.clone(),
                    source: Box::new(e),
                })?;
            }
            {
                let _cwd_guard = CwdGuard::change_to(&pack.dir)?;
                // A bare import needs no new module frame. Repeated
                // consult_module_string calls leave Scryer choice points on
                // the stack that can corrupt the next query on large roots.
                if source.trim() == format!(":- use_module('{}.pl').", pack.module) {
                    let goal = format!("use_module('{}.pl').", pack.module);
                    if !engine.query_succeeds(&goal)? {
                        return Err(Error::Query(format!("failed to import {}", pack.module)));
                    }
                } else {
                    engine.consult_module_str(&pack.module, source.clone())?;
                }
            }

            // The entrypoint normally imports the rest of the pack, so discovery
            // reads every Prolog source under the pack directory — a caller can
            // then introspect what is available even when an imported file is
            // not mentioned in the entrypoint source.
            let mut scan = PackScan {
                name: pack.module.clone(),
                defined: Default::default(),
                in_entrypoint: Default::default(),
                declared: Default::default(),
            };
            for path in discover_prolog_files(&pack.dir)? {
                let is_entrypoint = path == pack.entrypoint;
                let source = if is_entrypoint {
                    source.clone()
                } else {
                    std::fs::read_to_string(&path).map_err(|e| Error::PrologLoad {
                        path: path.clone(),
                        source: Box::new(e),
                    })?
                };
                let scanned = scan_clauses(&source);
                scan.defined.extend(scanned.iter().map(|c| c.head.clone()));
                if is_entrypoint {
                    // Tracked separately because WHERE a clause lives decides
                    // whether it survives a collision — see `SharedPredicate`.
                    scan.in_entrypoint.extend(scanned.iter().map(|c| c.head.clone()));
                }
                scan.declared.extend(scan_multifile(&source));
                clauses.extend(scanned);
            }

            pack_infos.push(PackInfo {
                name: pack.module.clone(),
                dir: pack.dir.clone(),
                predicate_count: scan.defined.len(),
            });
            scans.push(scan);
        }

        // Prolog sitting under the root but inside no pack. Not loaded — only
        // an entrypoint decides what runs — but still worth reporting, so a
        // stray file does not look like it vanished.
        let pack_dirs: Vec<&Path> = packs.iter().map(|p| p.dir.as_path()).collect();
        for path in discover_prolog_files(&dir)? {
            if pack_dirs.iter().any(|d| path.starts_with(d)) {
                continue;
            }
            let source = std::fs::read_to_string(&path).map_err(|e| Error::PrologLoad {
                path: path.clone(),
                source: Box::new(e),
            })?;
            clauses.extend(scan_clauses(&source));
        }

        let shared = shared_predicates(&scans);

        let mut all_predicates: Vec<PredicateSignature> =
            clauses.iter().map(|c| c.head.clone()).collect();
        all_predicates.sort();
        all_predicates.dedup();

        // Which of them DO something rather than describe something? Decided
        // over every clause in the pack at once, because the property is
        // transitive and a caller of an action is an action.
        let actions = interface_predicates(&clauses);
        let predicates: Vec<PredicateSignature> = all_predicates
            .iter()
            .filter(|p| !actions.contains(&p.name))
            .cloned()
            .collect();

        Ok(Self {
            engine,
            knowledge_dir: dir.to_path_buf(),
            all_predicates,
            predicates,
            packs: pack_infos,
            shared,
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

    /// Inferences this machine has run since it was built. Exposed so a
    /// caller can size a budget against real queries rather than guessing —
    /// `PrologEngine` has had this since the beginning, but nothing reached
    /// it through `KnowledgeBase`, which is part of why the budget the
    /// comment there describes was never actually built.
    pub fn inference_count(&mut self) -> u64 {
        self.engine.inference_count()
    }

    /// The predicates it is safe and meaningful to ASK — the pack's knowledge,
    /// with its interface left out. Discovered from the loaded source rather
    /// than hand-maintained, so a caller building question-answering on top of
    /// this (like `lexi_test`'s consult bridge) learns what SHAPES of question
    /// the base can answer without a Rust-side list of predicate names to keep
    /// in sync with the `.pl` files by hand.
    ///
    /// A knowledge pack contains more than knowledge. The shipped zoology pack
    /// also defines its own command-line front end, and `handle_command/1`
    /// scans identically to `carnivore/1` — same shape, same arity, both plain
    /// clause heads. Asking the first as though it were a fact runs
    /// `command_loop/0`, which is `write('> '), read(Command),
    /// handle_command(Command)`: it never yields an answer, and it took the
    /// host process to 19 GB in ninety seconds. So the filter is not a
    /// nicety — it is what makes this list safe to iterate.
    ///
    /// Filtered by [`interface_predicates`], which reads Prolog's own I/O
    /// builtins and no domain word whatsoever. Use [`Self::all_predicates`] to
    /// see everything, including what was excluded.
    pub fn predicates(&self) -> &[PredicateSignature] {
        &self.predicates
    }

    /// Every predicate the scan found, interface included.
    ///
    /// For introspection and for answering "why is this one not offered?" —
    /// the difference against [`Self::predicates`] is exactly the set judged
    /// to perform I/O. Do not drive question-answering from this: that is the
    /// bug it exists to document.
    pub fn all_predicates(&self) -> &[PredicateSignature] {
        &self.all_predicates
    }

    /// The packs this knowledge base was built from, in load order.
    ///
    /// A root may hold several — `knowledge/` ships `anatomy` beside `zoology`.
    /// Load order is by path, so it is stable across runs; that matters because
    /// an unguarded name collision is resolved by whichever pack loads LAST.
    pub fn packs(&self) -> &[PackInfo] {
        &self.packs
    }

    /// Predicates defined by more than one pack.
    ///
    /// Empty for a single-pack root. With two or more, this is the list a
    /// caller needs in order to know whether the packs are merely sharing a
    /// predicate (fine, and sometimes intended) or silently destroying each
    /// other's facts — see [`SharedPredicate::guarded`].
    pub fn shared_predicates(&self) -> &[SharedPredicate] {
        &self.shared
    }

    /// The shared predicates that are NOT declared `multifile` by every pack
    /// defining them, and whose clauses are therefore already lost.
    ///
    /// A convenience over [`Self::shared_predicates`] because this is the half
    /// that is always a bug. Non-empty means a pack loaded and its facts did
    /// not: no query can detect that afterwards, since the clauses never
    /// reached the database.
    pub fn unguarded_collisions(&self) -> Vec<&SharedPredicate> {
        self.shared.iter().filter(|s| !s.guarded).collect()
    }

    pub fn version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
}

/// What one pack's sources define, where, and what they declare.
struct PackScan {
    name: String,
    /// Every predicate the pack defines anywhere.
    defined: std::collections::BTreeSet<PredicateSignature>,
    /// Those with at least one clause in the ENTRYPOINT file, which is
    /// consulted under a per-pack module name and therefore cannot accumulate
    /// with another pack's clauses however it is declared.
    in_entrypoint: std::collections::BTreeSet<PredicateSignature>,
    /// Those declared `multifile`.
    declared: std::collections::BTreeSet<PredicateSignature>,
}

impl PackScan {
    /// Would this pack's clauses for `signature` survive colliding with
    /// another pack's? Both conditions are measured, not assumed — see the
    /// table on [`SharedPredicate::guarded`].
    fn keeps(&self, signature: &PredicateSignature) -> bool {
        self.declared.contains(signature) && !self.in_entrypoint.contains(signature)
    }
}

/// Which predicates does more than one pack define, and is each one safe?
///
/// A predicate defined by two packs survives intact only if EVERY defining pack
/// both declares it `multifile` and keeps its clauses out of the entrypoint.
/// Scryer does not warn when colliding definitions arrive from separate
/// consults, so nothing else reports this.
fn shared_predicates(scans: &[PackScan]) -> Vec<SharedPredicate> {
    let mut owners: std::collections::BTreeMap<&PredicateSignature, Vec<usize>> =
        std::collections::BTreeMap::new();
    for (index, scan) in scans.iter().enumerate() {
        for signature in &scan.defined {
            owners.entry(signature).or_default().push(index);
        }
    }

    owners
        .into_iter()
        .filter(|(_, packs)| packs.len() > 1)
        .map(|(signature, indices)| SharedPredicate {
            signature: signature.clone(),
            guarded: indices.iter().all(|i| scans[*i].keeps(signature)),
            packs: indices.iter().map(|i| scans[*i].name.clone()).collect(),
        })
        .collect()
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
/// The working directory is process-wide, not per-thread, so two loads
/// on two threads would move it under each other: one pack's `use_module`
/// would resolve against the other's directory. That is not hypothetical —
/// it is what made lexi_test's unit tests, which each load the pack, fail
/// one at a time and at random. `CWD_LOCK` serialises every guard, so
/// loads in one process take turns. It cannot protect code that does
/// relative-path I/O WITHOUT a guard; don't do that during a load.
static CWD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct CwdGuard {
    previous: PathBuf,
    // Declared after `previous` and released only after `Drop::drop` has
    // put the directory back, so the next load starts from the right place.
    _turn: std::sync::MutexGuard<'static, ()>,
}

impl CwdGuard {
    fn change_to(dir: &Path) -> Result<Self> {
        // A panic in another load poisons the lock but leaves nothing to
        // repair: the guard that panicked restored the directory on unwind.
        let turn = CWD_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let previous = std::env::current_dir().map_err(|e| Error::PrologLoad {
            path: dir.to_path_buf(),
            source: Box::new(e),
        })?;
        std::env::set_current_dir(dir).map_err(|e| Error::PrologLoad {
            path: dir.to_path_buf(),
            source: Box::new(e),
        })?;
        Ok(Self { previous, _turn: turn })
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
/// Only the loading path needs clauses; the scan's own tests are written
/// against the signatures, which is the part whose behaviour they pin.
#[cfg(test)]
fn scan_predicates(source: &str) -> Vec<PredicateSignature> {
    let mut found: Vec<PredicateSignature> =
        scan_clauses(source).into_iter().map(|c| c.head).collect();
    found.sort();
    found.dedup();
    found
}

/// One clause: what it defines, and what its body calls.
///
/// The body is kept because a predicate's NAME and ARITY say nothing about
/// whether asking it is safe — `handle_command/1` and `carnivore/1` are
/// indistinguishable until you look at what they do.
#[derive(Debug, Clone)]
struct ScannedClause {
    head: PredicateSignature,
    /// Functor names appearing in the body, in source order. Facts have none.
    calls: Vec<String>,
}

/// Scans Prolog source text into clauses.
fn scan_clauses(source: &str) -> Vec<ScannedClause> {
    let stripped = strip_comments(source);
    let mut found = Vec::new();

    for clause in split_clauses(&stripped) {
        let clause = clause.trim();
        if clause.is_empty() || clause.starts_with(":-") {
            continue; // a directive, not a fact/rule definition
        }
        // `split_once` rather than `split`, so a body containing further `:-`
        // text cannot lose everything after the second one.
        let (head, body) = match clause.split_once(":-") {
            Some((head, body)) => (head.trim(), body),
            None => (clause, ""),
        };
        if let Some(head) = parse_head(head) {
            found.push(ScannedClause { head, calls: body_goals(body) });
        }
    }
    found
}

/// Prolog builtins that DO something rather than describe something.
///
/// These are names from the LANGUAGE, not from any domain — which is what
/// keeps the "no domain word is compiled into Rust" rule intact. A chemistry
/// pack dropped in beside zoology is classified by the same list, because
/// `write/1` means the same thing in every pack. Adding a domain predicate
/// here would be the bug this design exists to avoid.
const SIDE_EFFECTING_BUILTINS: &[&str] = &[
    // Output.
    "write", "writeln", "write_canonical", "writeq", "write_term", "print",
    "portray_clause", "nl", "tab", "format", "put_char", "flush_output",
    // Input — the dangerous half. `read/1` on an interactive stream BLOCKS,
    // and on a closed one returns end_of_file forever, which is how the
    // zoology REPL span at 130 MB/s.
    "read", "read_term", "get_char", "peek_char", "get_byte", "peek_byte",
    // Streams.
    "open", "close", "see", "seen", "tell", "told", "set_output", "set_input",
    // Control of the process itself.
    "halt",
    // The database. A pack that rewrites itself mid-question is not a fact
    // source, and repeating the question would not repeat the answer.
    "assert", "asserta", "assertz", "retract", "retractall",
];

/// Which predicates perform I/O, directly or through something they call?
///
/// The distinction that matters is not rule-versus-fact — `carnivore/1`,
/// `animal/1` and `warm_blooded/1` are all rules and all perfectly good
/// knowledge. It is whether the predicate DESCRIBES something or DOES
/// something. A knowledge pack's front end does something; its knowledge does
/// not.
///
/// Transitive, to a fixpoint, because the pack's own dispatcher reaches I/O
/// one level down: `handle_command/1` calls `command_loop/0` calls `read/1`.
/// Closing over that is what catches the mutual recursion between them.
///
/// Matched by NAME, ignoring arity: this reads source text with a heuristic
/// scanner (see [`scan_predicates`]), and resolving arity through `call/N`,
/// operators and meta-calls is beyond what that scanner honestly knows. Name
/// alone is the conservative choice, and conservative is the right direction
/// here — over-matching hides a predicate from questions, which loses a fact
/// and is recoverable; under-matching hangs the host, which is not. The
/// inference budget in `prolog.rs` covers whatever still slips through.
fn interface_predicates(clauses: &[ScannedClause]) -> std::collections::BTreeSet<String> {
    let mut actions: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    // Seed: a clause whose body names an I/O builtin.
    for clause in clauses {
        if clause.calls.iter().any(|c| SIDE_EFFECTING_BUILTINS.contains(&c.as_str())) {
            actions.insert(clause.head.name.clone());
        }
    }

    // Close: a clause that calls an action is itself an action.
    loop {
        let mut grew = false;
        for clause in clauses {
            if actions.contains(&clause.head.name) {
                continue;
            }
            if clause.calls.iter().any(|c| actions.contains(c)) {
                actions.insert(clause.head.name.clone());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }

    actions
}

/// The functor names appearing in a clause body.
///
/// Deliberately crude: every lowercase-atom token that is not inside quotes.
/// That over-collects — argument atoms come back too — but over-collection is
/// harmless here, because a name only matters if it also names a builtin or a
/// known action. It runs on RULE bodies only; a fact has no body, so the bulk
/// of a knowledge pack cannot be misjudged by it at all.
fn body_goals(body: &str) -> Vec<String> {
    let mut goals = Vec::new();
    let mut chars = body.char_indices().peekable();

    while let Some((i, c)) = chars.next() {
        // Skip quoted atoms and strings whole: `write('Unknown command: ')`
        // must contribute `write`, and nothing from inside the quotes.
        if c == '\'' || c == '"' {
            for (_, c2) in chars.by_ref() {
                if c2 == c {
                    break;
                }
            }
            continue;
        }
        if !c.is_ascii_lowercase() {
            continue;
        }
        // A lowercase token, but only when it STARTS one — otherwise the tail
        // of every variable and compound name is read as its own goal.
        if i > 0 {
            let prev = body[..i].chars().next_back().unwrap_or(' ');
            if prev.is_alphanumeric() || prev == '_' {
                continue;
            }
        }
        let mut end = body.len();
        for (j, c2) in body[i..].char_indices() {
            if !(c2.is_alphanumeric() || c2 == '_') {
                end = i + j;
                break;
            }
        }
        goals.push(body[i..end].to_string());
        // Resume after the token.
        while chars.peek().is_some_and(|(j, _)| *j < end) {
            chars.next();
        }
    }
    goals
}

/// Scans source text for `:- multifile(name/arity).` declarations.
///
/// A separate pass because [`scan_clauses`] discards directives — they define
/// no predicate, which is the right call for "what can I ask" and the wrong one
/// for "will these two packs destroy each other". Accepts the parenthesised and
/// bare forms, and a comma-separated list, since all three are legal and the
/// shipped packs use the first.
///
/// Same heuristic status as the rest of this scanner: a missed declaration
/// reports a collision as unguarded when it is fine, which is a false alarm a
/// human can check. It cannot go the other way and call a real collision safe,
/// because that would require inventing a declaration that is not in the text.
fn scan_multifile(source: &str) -> Vec<PredicateSignature> {
    let stripped = strip_comments(source);
    let mut found = Vec::new();

    for clause in split_clauses(&stripped) {
        let Some(rest) = clause.trim().strip_prefix(":-") else {
            continue;
        };
        let Some(rest) = rest.trim().strip_prefix("multifile") else {
            continue;
        };
        // `multifile(a/1, b/2)` and `multifile a/1` are both legal.
        let rest = rest.trim();
        let inner = rest
            .strip_prefix('(')
            .map(|s| s.trim_end_matches(')'))
            .unwrap_or(rest);
        found.extend(inner.split(',').filter_map(|item| parse_indicator(item.trim())));
    }
    found
}

/// Parses a `name/arity` predicate indicator.
fn parse_indicator(text: &str) -> Option<PredicateSignature> {
    let (name, arity) = text.rsplit_once('/')?;
    let name = name.trim();
    if !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        return None;
    }
    Some(PredicateSignature { name: name.to_string(), arity: arity.trim().parse().ok()? })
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

    #[test]
    fn noun_relations_load_once_and_coexist_across_packs() {
        let _serial = serialized();
        let mut facts = NounFacts::load(
            &knowledge_root(),
            &["capital_city", "made_of", "continent"],
        ).unwrap();
        assert!(facts.values("made_of", "unknown_noun").unwrap().is_empty());
        assert!(facts.engine.is_none());
        assert_eq!(facts.pending.len(), 3);
        for (predicate, noun, expected, pending) in [
            ("capital_city", "nepal", "Kathmandu", 2),
            ("made_of", "scarf", "wool", 1),
            ("made_of", "kettle", "steel", 1),
            ("continent", "nepal", "Asia", 0),
            ("capital_city", "nepal", "Kathmandu", 0),
        ] {
            let answers = facts.values(predicate, noun).unwrap();
            assert_eq!(answers.len(), 1);
            assert!(crate::prolog::term_to_display(&answers[0]).eq_ignore_ascii_case(expected));
            assert_eq!(facts.pending.len(), pending);
        }
    }

    /// Every way of naming the same thing must load the same thing — and
    /// naming the ROOT is not the same as naming one pack inside it.
    ///
    /// This used to assert `by_root == by_zoology`, which was true only while
    /// zoology was the sole pack. The anatomy pack made the root a genuine
    /// container, so the relationship is now containment: each pack is a
    /// SUBSET of the root, and the root is nothing more than its packs.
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

        // The ROOT holds no entrypoint of its own — it must reach the packs in
        // its subdirectories, which is what broke when zoology/ was introduced.
        let by_root = KnowledgeBase::from_directory(&root).expect("pack root should load");
        // A RELATIVE path: resolved before the CWD guard moves the process, or
        // it would resolve against the pack directory and find nothing.
        let by_relative =
            KnowledgeBase::from_directory(&relative).expect("a relative path should load");

        assert_eq!(by_root.predicates(), by_relative.predicates());
        assert!(!by_root.predicates().is_empty());

        // Naming a pack directly loads that pack and no other.
        let root_predicates: std::collections::BTreeSet<&PredicateSignature> =
            by_root.predicates().iter().collect();
        for pack in by_root.packs() {
            let alone = KnowledgeBase::from_directory(&pack.dir).expect("pack dir should load");
            assert!(!alone.predicates().is_empty(), "{} loaded nothing", pack.name);
            for signature in alone.predicates() {
                assert!(
                    root_predicates.contains(signature),
                    "{}/{} is in pack {} but missing from the root",
                    signature.name,
                    signature.arity,
                    pack.name
                );
            }
            assert_eq!(alone.packs().len(), 1, "a pack directory is one pack");
        }
    }

    /// The shipped root holds more than one pack, and they must not corrupt
    /// each other.
    ///
    /// The pack boundary is NOT a namespace boundary — see [`SharedPredicate`].
    /// The first draft of the anatomy pack collided with zoology on six
    /// interface predicates (`main/0`, `command_loop/0`, `print_welcome/0`, …)
    /// and Scryer silently discarded one pack's clauses for each. This is the
    /// standing check that no such collision ships, and it is written against
    /// whatever packs exist rather than against a list of names, so a third
    /// pack is covered the day it is added.
    #[test]
    fn the_shipped_packs_do_not_destroy_each_others_clauses() {
        let _serial = serialized();
        let root = knowledge_root();
        if !root.is_dir() {
            return;
        }
        let kb = KnowledgeBase::from_directory(&root).expect("pack root should load");
        assert!(kb.packs().len() > 1, "this test is about a multi-pack root");

        let unguarded = kb.unguarded_collisions();
        assert!(
            unguarded.is_empty(),
            "these predicates are defined by several packs without multifile, \
             so all but the last-loaded pack's clauses were silently discarded: {:?}",
            unguarded
                .iter()
                .map(|s| format!(
                    "{}/{} ({})",
                    s.signature.name,
                    s.signature.arity,
                    s.packs.join(" + ")
                ))
                .collect::<Vec<_>>()
        );

        // ...and the control: a shared name that IS guarded stays additive, so
        // the assertion above cannot be satisfied by the packs sharing nothing.
        let mut kb = kb;
        for goal in [
            "item_location(towel, bathroom).",
            "useful_item(drying, towel).",
            "made_of(wire, copper).",
            "material_behavior(copper, electrically_conductive).",
            "property_process(electrically_conductive, electrical_conduction).",
            "made_of(scarf, wool).",
            "made_of(kettle, steel).",
            "building_room(museum, gallery).",
            "capital_city(nepal, kathmandu).",
            "typical_inhabitant(tundra, arctic_fox).",
            "infrastructure_role(reservoir, storing_water).",
            "part_of(patella, skeletal_system).",
            "noun_kind(apple, fruit).",
            "measures(barometer, air_pressure).",
            "plant_whole(petal, flower).",
            "shelter(beaver, lodge).",
            "noun_kind(soccer, team_sport).",
            "noun_kind(bicycle, land_vehicle).",
            "team_size(soccer, 11).",
            "wheel_count(bicycle, 2).",
            "fruit_type(apple, pome).",
        ] {
            assert!(kb.query_succeeds(goal).expect("query"), "{goal}");
        }
        assert!(
            kb.query_succeeds("common_name(lion, 'Lion').").expect("query"),
            "zoology's clause for the shared predicate must survive"
        );
        assert!(
            kb.query_succeeds("common_name(heart, 'Heart').").expect("query"),
            "anatomy's clause for the same predicate must survive too"
        );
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

    /// A pack's own front end must not be offered as something to ask.
    ///
    /// Domain-free on purpose: the rule is about Prolog, so the test says
    /// nothing about zoology and would hold for a chemistry pack unchanged.
    #[test]
    fn a_packs_own_front_end_is_not_offered_as_knowledge() {
        let _serial = serialized();
        let root = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            root.path().join("main.pl"),
            // Knowledge...
            "boiling_point_c(water, 100).\n\
             solvent(water).\n\
             miscible(X) :- solvent(X).\n\
             % ...and the pack's interface, which merely LOOKS the same.\n\
             menu :- write('> '), read(C), handle(C).\n\
             handle(quit) :- !.\n\
             handle(C) :- write('unknown: '), write(C), nl, menu.\n\
             report(X) :- boiling_point_c(X, T), show(T).\n\
             show(T) :- write(T), nl.\n",
        )
        .expect("pack");

        let kb = KnowledgeBase::from_directory(root.path()).expect("pack should load");
        let askable: Vec<&str> = kb.predicates().iter().map(|p| p.name.as_str()).collect();
        let all: Vec<&str> = kb.all_predicates().iter().map(|p| p.name.as_str()).collect();

        // Knowledge survives, rules included.
        for keep in ["boiling_point_c", "solvent", "miscible"] {
            assert!(askable.contains(&keep), "{keep} is knowledge and must stay askable");
        }
        // Anything that DOES something is withheld — including `handle`, which
        // only reaches I/O through `menu`, and `report`, which reaches it two
        // levels down through `show`. That transitivity is the whole point:
        // the pack's dispatcher never calls `read/1` itself.
        for drop in ["menu", "handle", "show", "report"] {
            assert!(!askable.contains(&drop), "{drop} performs I/O and must not be offered");
            assert!(all.contains(&drop), "but it must still be visible for introspection");
        }
    }

    /// Regression, named after the real thing: asking the shipped pack's REPL
    /// as though it were a fact took the host process to 19 GB in ninety
    /// seconds at about 130 MB/s. Two independent guards now stop it, and this
    /// pins the first — `handle_command/1` is never handed to a caller at all.
    #[test]
    fn the_shipped_packs_repl_is_never_handed_out() {
        let _serial = serialized();
        let root = knowledge_root();
        if !root.is_dir() {
            return; // the pack is optional
        }
        let kb = KnowledgeBase::from_directory(&root).expect("pack should load");
        let askable: Vec<&str> = kb.predicates().iter().map(|p| p.name.as_str()).collect();

        // The three that provably do not terminate under an unbound query,
        // found by sweeping every arity-1 predicate in the pack.
        for repl in ["handle_command", "command_loop", "print_list", "print_traits"] {
            assert!(
                !askable.contains(&repl),
                "{repl} is interface, not knowledge, and must not be askable"
            );
        }
        // And the zoology is untouched — a filter that ate the facts would
        // pass the assertions above while destroying the pack.
        for fact in ["animal", "mammal", "carnivore", "weight_kg", "diet_type"] {
            assert!(askable.contains(&fact), "{fact} must remain askable");
        }
        assert!(
            kb.predicates().len() > kb.all_predicates().len() * 9 / 10,
            "the filter should remove a handful of predicates, not most of them"
        );
    }

    /// The detector must fire when a collision is real.
    ///
    /// The shipped root is clean, so the test above can only ever confirm the
    /// good case — and a detector that returns nothing unconditionally would
    /// pass it. This builds the bad case deliberately: two packs, one shared
    /// name declared multifile on both sides (safe, additive) and one not
    /// (unsafe, one pack's clause is gone). Domain-free names, because the rule
    /// is about Prolog rather than about zoology or anatomy.
    ///
    /// The facts sit in a `use_module`'d file rather than in the entrypoint —
    /// the shape both shipped packs use, and the only one where `multifile` can
    /// save anything. Writing them into `main.pl` instead loses a clause even
    /// when both packs declare it, because the entrypoint is consulted under a
    /// per-pack module name. Measured in `examples/probe_collision_matrix.rs`,
    /// and it is why `guarded` tests where a clause lives as well as how it is
    /// declared.
    #[test]
    fn a_collision_between_packs_is_reported_and_graded() {
        let _serial = serialized();
        let root = tempfile::tempdir().expect("tempdir");
        for (pack, facts) in [
            (
                "alpha",
                ":- multifile(shared_ok/2).\n\
                 shared_ok(a, 1).\n\
                 clashes(a, 1).\n\
                 alpha_only(a).\n",
            ),
            (
                "beta",
                ":- multifile(shared_ok/2).\n\
                 shared_ok(b, 2).\n\
                 clashes(b, 2).\n\
                 beta_only(b).\n",
            ),
        ] {
            let dir = root.path().join(pack);
            std::fs::create_dir(&dir).expect("pack dir");
            std::fs::write(dir.join("main.pl"), ":- use_module('facts.pl').\n")
                .expect("entrypoint");
            std::fs::write(dir.join("facts.pl"), facts).expect("facts");
        }

        let mut kb = KnowledgeBase::from_directory(root.path()).expect("both packs should load");
        assert_eq!(kb.packs().len(), 2);

        let shared: std::collections::BTreeMap<&str, bool> = kb
            .shared_predicates()
            .iter()
            .map(|s| (s.signature.name.as_str(), s.guarded))
            .collect();
        assert_eq!(shared.get("shared_ok"), Some(&true), "declared by both — safe");
        assert_eq!(shared.get("clashes"), Some(&false), "declared by neither — lossy");
        assert!(!shared.contains_key("alpha_only"), "a name only one pack defines is not shared");

        assert_eq!(
            kb.unguarded_collisions().len(),
            1,
            "exactly the undeclared one is a defect"
        );

        // And the report is TRUE, not merely plausible: the guarded predicate
        // really does answer for both packs, and the unguarded one really has
        // lost a clause. Without this, `guarded` could be any arbitrary flag.
        assert!(kb.query_succeeds("shared_ok(a, 1).").expect("query"));
        assert!(kb.query_succeeds("shared_ok(b, 2).").expect("query"));
        let surviving = kb.query_all("clashes(S, _).").expect("query").len();
        assert_eq!(surviving, 1, "one pack's clauses for the clash are gone");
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