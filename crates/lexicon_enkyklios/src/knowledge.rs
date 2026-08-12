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
}

impl KnowledgeBase {
    /// Builds a knowledge base from an explicit directory containing
    /// `.pl` files (e.g. `<crate_root>/knowledge/zoology`). Every
    /// `.pl` file directly in the directory is consulted as its own
    /// module, named after the file stem, so `snake.pl` becomes module
    /// `snake` and can't accidentally clobber `wolf.pl`'s predicates
    /// if they happen to share a name — the old master-file approach
    /// consulted everything into one flat space.
    ///
    /// This replaces the old runtime directory-guessing
    /// (`find_knowledge_dir`, which tried a dozen candidate paths
    /// relative to `CARGO_MANIFEST_DIR`/cwd/workspace root). Resolve
    /// the path explicitly at the call site instead — e.g. with
    /// `concat!(env!("CARGO_MANIFEST_DIR"), "/knowledge/zoology")` for
    /// a compile-time-fixed layout, or a config value if Lexi should
    /// be able to point at a user's own knowledge pack.
    pub fn from_directory<P: AsRef<Path>>(dir: P) -> Result<Self> {
        let dir = dir.as_ref();
        if !dir.is_dir() {
            return Err(Error::KnowledgeDirNotFound(format!(
                "not a directory: {}",
                dir.display()
            )));
        }

        let mut engine = PrologEngine::new();
        let mut loaded_any = false;

        // animals.pl (and files it may `consult`/`use_module` inside
        // the mammals/, reptiles/, etc. subdirectories) uses paths
        // relative to this directory. consult_module_string() loads
        // from an in-memory string, so there's no file location for
        // Scryer to resolve those relative paths against — it falls
        // back to the process's current working directory. Point cwd
        // at `dir` for the duration of the load so those directives
        // resolve the same way they did when the old code loaded
        // animals.pl as a real file via the `scryer-prolog -l` flag.
        // Restored via the guard below even if consulting fails.
        let _cwd_guard = CwdGuard::change_to(dir)?;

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
            if path.extension().and_then(|e| e.to_str()) != Some("pl") {
                continue;
            }
            let module_name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| Error::KnowledgeDirNotFound(format!(
                    "non-UTF-8 filename: {}",
                    path.display()
                )))?
                .to_string();
            engine.consult_file(&module_name, &path)?;
            loaded_any = true;
        }

        if !loaded_any {
            return Err(Error::KnowledgeDirNotFound(format!(
                "no .pl files found in {}",
                dir.display()
            )));
        }

        Ok(Self {
            engine,
            knowledge_dir: dir.to_path_buf(),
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

    pub fn version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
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