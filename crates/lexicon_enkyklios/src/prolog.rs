//! Embedded Scryer Prolog integration for the knowledge base.
//!
//! This replaces the old subprocess + stdout-scraping approach with the
//! real `scryer-prolog` library API (`Machine` / `MachineBuilder`).
//! Everything here runs the Prolog engine in-process: no child process,
//! no `which` lookup for a `scryer-prolog` binary, no parsing of printed
//! REPL output. Answers come back as structured `Term`s.
//!
//! IMPORTANT: `scryer_prolog::Machine` is `!Send` and `!Sync` (it holds
//! interior state that isn't safe to share across threads). That means
//! a `KnowledgeBase` built on top of this cannot be wrapped in
//! `Arc<Mutex<Machine>>` and called from arbitrary threads/async tasks
//! the way the old subprocess-based `PrologEngine` was. Two common ways
//! to deal with that when wiring this into Lexi:
//!   1. Own one `Machine` per worker thread (e.g. a dedicated "prolog"
//!      thread that owns it and receives queries over an `mpsc`
//!      channel), or
//!   2. Keep `KnowledgeBase` single-threaded / `!Send` too, and only
//!      touch it from whichever task/thread constructed it.
//! Don't try to force it into `Arc<Mutex<_>>` — it won't compile, and
//! if it did, `Mutex` doesn't make a `!Sync` type safe to share anyway.

use scryer_prolog::{LeafAnswer, Machine, MachineBuilder, Term};
use std::collections::HashMap;
use std::path::Path;

use crate::error::{Error, Result};

/// Thin wrapper around an embedded Scryer Prolog `Machine`.
pub struct PrologEngine {
    machine: Machine,
}

impl PrologEngine {
    /// Creates a new engine with an empty database.
    pub fn new() -> Self {
        Self {
            machine: MachineBuilder::new().build(),
        }
    }

    /// Loads Prolog source text into a module. This is the in-process
    /// equivalent of `consult/1` on a string rather than a file path,
    /// so there's no filesystem round-trip and no path-escaping to get
    /// wrong. `module_name` should be stable and unique per logical
    /// knowledge unit (e.g. "zoology") so re-loading doesn't collide.
    pub fn consult_module_str(&mut self, module_name: &str, source: impl Into<String>) {
        self.machine.consult_module_string(module_name, source);
    }

    /// Convenience: reads a `.pl` file from disk and consults it under
    /// the given module name.
    pub fn consult_file(&mut self, module_name: &str, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let source = std::fs::read_to_string(path).map_err(|e| Error::PrologLoad {
            path: path.to_path_buf(),
            source: Box::new(e),
        })?;
        self.consult_module_str(module_name, source);
        Ok(())
    }

    /// Runs a query and collects every solution as a map of variable
    /// name -> `Term`. No text parsing: bindings come back as
    /// `BTreeMap<String, Term>` directly from the engine.
    ///
    /// A query that fails yields `Ok(vec![])`, not an error — failure
    /// is a normal Prolog outcome, distinct from a query that raised
    /// an exception (`LeafAnswer::Exception`) or a caller-side error
    /// (`Err`).
    pub fn query_all(&mut self, query: impl Into<String>) -> Result<Vec<HashMap<String, Term>>> {
        let mut results = Vec::new();
        for answer in self.machine.run_query(query) {
            match answer {
                Ok(LeafAnswer::LeafAnswer { bindings, .. }) => {
                    results.push(bindings.into_iter().collect());
                }
                Ok(LeafAnswer::True) => {
                    // Succeeded with no bindings (e.g. a ground query).
                    results.push(HashMap::new());
                }
                Ok(LeafAnswer::False) => break,
                Ok(LeafAnswer::Exception(term)) => {
                    return Err(Error::Query(format!("{term:?}")));
                }
                Err(term) => {
                    // QueryState::Item is Result<LeafAnswer, Term> —
                    // the Err side is a caller/engine-level error term
                    // (e.g. malformed query), not a Prolog exception.
                    return Err(Error::Query(format!("{term:?}")));
                }
            }
        }
        Ok(results)
    }

    /// Runs a query expected to have at most one solution and returns
    /// whether it succeeded at all.
    pub fn query_succeeds(&mut self, query: impl Into<String>) -> Result<bool> {
        for answer in self.machine.run_query(query) {
            return match answer {
                Ok(LeafAnswer::False) => Ok(false),
                Ok(LeafAnswer::Exception(term)) => Err(Error::Query(format!("{term:?}"))),
                Err(term) => Err(Error::Query(format!("{term:?}"))),
                Ok(_) => Ok(true),
            };
        }
        Ok(false)
    }

    /// Gets the current inference count (useful for a "did this query
    /// blow the budget" guard when Lexi calls into the KB).
    pub fn inference_count(&mut self) -> u64 {
        self.machine.get_inference_count()
    }
}

impl Default for PrologEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Converts a `Term` into a plain Rust value your callers can match on
/// without touching `scryer_prolog` types directly. This is the
/// boundary layer that used to be ad hoc string splitting.
pub fn term_to_display(term: &Term) -> String {
    match term {
        Term::Atom(a) => a.clone(),
        Term::String(s) => s.clone(),
        Term::Integer(i) => i.to_string(),
        Term::Rational(r) => r.to_string(),
        Term::Float(f) => f.to_string(),
        Term::Var(v) => v.clone(),
        Term::List(items) => {
            let inner: Vec<String> = items.iter().map(term_to_display).collect();
            format!("[{}]", inner.join(", "))
        }
        Term::Compound(functor, args) => {
            let inner: Vec<String> = args.iter().map(term_to_display).collect();
            format!("{}({})", functor, inner.join(", "))
        }
        // `Term` is #[non_exhaustive] — the crate can add variants in a
        // non-breaking release, so this arm has to exist even though it
        // covers nothing today. If a build ever hits this, it means
        // scryer-prolog added a new term kind; the fallback keeps you
        // compiling instead of hard-erroring, but you'll want to check
        // the changelog and give it a real branch above.
        other => format!("{other:?}"),
    }
}