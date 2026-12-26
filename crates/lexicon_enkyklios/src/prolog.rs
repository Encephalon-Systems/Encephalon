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

use scryer_prolog::{LeafAnswer, Machine, MachineBuilder, StreamConfig, Term};
use std::collections::HashMap;
use std::path::Path;

use crate::error::{Error, Result};

/// Inferences one query may run before it is cut off.
///
/// Sized from measurement, not taste (`examples/probe_inference_limit.rs`):
/// the widest honest query in the shipped pack — `is_species(S)`, 1,482
/// solutions — costs 1,519 inferences, and every other real query costs less
/// than a thousand. A runaway burns 100,000 inferences in 14ms. So this sits
/// roughly 660x above anything real and still trips in about 140ms, which is
/// imperceptible inside a chat turn. Both margins are two orders of magnitude;
/// that gap is the whole reason a fixed constant is safe here.
pub const INFERENCE_BUDGET: u64 = 1_000_000;

/// The variable `call_with_inference_limit/3` reports the outcome in.
///
/// Stripped from every result before it reaches a caller, so wrapping is
/// invisible. Named with a trailing `__` because it shares a namespace with
/// whatever variables the caller wrote in their own query.
const BUDGET_VAR: &str = "EnkykliosBudget__";

/// The outcome atom that means the goal was cut off rather than finished.
const BUDGET_EXCEEDED: &str = "inference_limit_exceeded";

/// Thin wrapper around an embedded Scryer Prolog `Machine`.
pub struct PrologEngine {
    machine: Machine,
}

impl PrologEngine {
    /// Creates a new engine with an empty database.
    pub fn new() -> Self {
        // Pinned, not inherited. `StreamConfig::in_memory()` is the current
        // default, but relying on that is how the bridge would one day start
        // reading the USER's keystrokes: a knowledge pack may call `read/1`
        // (the shipped zoology pack's `command_loop/0` does), and against
        // stdin that BLOCKS on a terminal — a hang no inference budget can
        // interrupt, because a blocked goal runs no inferences. Against an
        // empty string it returns `end_of_file` at once and the budget applies
        // normally. Stated explicitly so a scryer release cannot change it
        // silently.
        let mut machine = MachineBuilder::new()
            .with_streams(StreamConfig::in_memory())
            .build();
        // `call_with_inference_limit/3` lives in `library(iso_ext)` and is not
        // available bare — without this import every bounded query would raise
        // existence_error and the budget would silently never apply. Imported
        // once here rather than per query, and the result is deliberately
        // ignored: a Scryer without iso_ext still runs unbounded queries, which
        // is the old behaviour, and refusing to build the machine at all would
        // be a worse trade than losing the guard.
        let _ = machine.run_query("use_module(library(iso_ext)).").count();
        Self { machine }
    }

    /// Wraps a goal so it cannot run forever.
    ///
    /// The knowledge base executes Prolog written by whoever authored the
    /// pack, and some of it is not a fact at all — the shipped zoology pack
    /// ships an interactive REPL (`handle_command/1` -> `command_loop/0`)
    /// whose catch-all clause loops on `read/1` and never yields. Asking that
    /// as though it were a fact hangs the host process and grows its memory
    /// by about 130 MB/s until the machine dies.
    ///
    /// `KnowledgeBase::predicates` now keeps such predicates out of a
    /// caller's hands, but that filter is a static scan of source text and so
    /// a heuristic. This is the guarantee underneath it: whatever gets asked,
    /// and whatever a future pack contains, a query returns.
    fn bounded(query: &str) -> String {
        let goal = query.trim().trim_end_matches('.').trim();
        format!("call_with_inference_limit(({goal}), {INFERENCE_BUDGET}, {BUDGET_VAR}).")
    }

    /// As [`Self::bounded`], but committed to the FIRST solution.
    ///
    /// `once/1` is not an optimization here, it is what keeps the wrapper
    /// safe. A `QueryState` dropped while solutions remain unwinds a trail
    /// that `call_with_inference_limit/3` has left choice points on, and
    /// Scryer panics inside `unwind_trail` — an abort, not a catchable unwind,
    /// because it happens in a destructor. Answering "did this succeed?" by
    /// taking one answer and walking away is exactly that pattern. `once/1`
    /// removes the choice point instead of abandoning it, so the iterator ends
    /// on its own after one answer and there is nothing left to drop.
    fn bounded_once(query: &str) -> String {
        let goal = query.trim().trim_end_matches('.').trim();
        format!("call_with_inference_limit(once(({goal})), {INFERENCE_BUDGET}, {BUDGET_VAR}).")
    }

    /// Removes the budget variable from one solution, reporting whether the
    /// goal was cut off rather than finished.
    fn took_budget(bindings: &mut HashMap<String, Term>) -> bool {
        matches!(
            bindings.remove(BUDGET_VAR),
            Some(Term::Atom(outcome)) if outcome == BUDGET_EXCEEDED
        )
    }

    /// Loads Prolog source text into a module. This is the in-process
    /// equivalent of `consult/1` on a string rather than a file path,
    /// so there's no filesystem round-trip and no path-escaping to get
    /// wrong. `module_name` should be stable and unique per logical
    /// knowledge unit (e.g. "zoology") so re-loading doesn't collide.
    ///
    /// Refused, and nothing loaded, when the source reaches outside the
    /// knowledge (`safeguard.rs`).
    pub fn consult_module_str(&mut self, module_name: &str, source: impl Into<String>) -> Result<()> {
        let source = source.into();
        guard(&source)?;
        self.machine.consult_module_string(module_name, source);
        Ok(())
    }

    /// Convenience: reads a `.pl` file from disk and consults it under
    /// the given module name.
    pub fn consult_file(&mut self, module_name: &str, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let source = std::fs::read_to_string(path).map_err(|e| Error::PrologLoad {
            path: path.to_path_buf(),
            source: Box::new(e),
        })?;
        self.consult_module_str(module_name, source)?;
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
    ///
    /// Bounded by [`INFERENCE_BUDGET`]. Wrapping is answer-preserving —
    /// verified solution-for-solution against the bare query, including the
    /// pack's widest enumeration — so this returns exactly what it always did
    /// except that a runaway now ends in [`Error::Budget`] instead of never.
    pub fn query_all(&mut self, query: impl Into<String>) -> Result<Vec<HashMap<String, Term>>> {
        let query = query.into();
        guard(&query)?;
        // Drained to the end BEFORE anything is inspected. Every early return
        // in the old body dropped the iterator with solutions still in it,
        // which is the abort described on `bounded_once`. Draining is
        // affordable only because the budget now guarantees the drain ends.
        let answers: Vec<_> = self.machine.run_query(Self::bounded(&query)).collect();

        let mut results = Vec::new();
        for answer in answers {
            match answer {
                Ok(LeafAnswer::LeafAnswer { bindings, .. }) => {
                    let mut bindings: HashMap<String, Term> = bindings.into_iter().collect();
                    if Self::took_budget(&mut bindings) {
                        return Err(Error::Budget { query, limit: INFERENCE_BUDGET });
                    }
                    results.push(bindings);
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
    ///
    /// Bounded by [`INFERENCE_BUDGET`]. This is the call that actually hung:
    /// `query_succeeds("handle_command(lion).")` asks for one answer from a
    /// goal that never produces one, so it never returned at all.
    pub fn query_succeeds(&mut self, query: impl Into<String>) -> Result<bool> {
        let query = query.into();
        guard(&query)?;
        // `once/1` inside, drained outside: between them there is never a
        // partially-consumed query to drop. See `bounded_once`.
        let answers: Vec<_> = self.machine.run_query(Self::bounded_once(&query)).collect();

        let Some(answer) = answers.into_iter().next() else {
            return Ok(false);
        };
        match answer {
            Ok(LeafAnswer::False) => Ok(false),
            Ok(LeafAnswer::Exception(term)) => Err(Error::Query(format!("{term:?}"))),
            Err(term) => Err(Error::Query(format!("{term:?}"))),
            Ok(LeafAnswer::LeafAnswer { bindings, .. }) => {
                let mut bindings: HashMap<String, Term> = bindings.into_iter().collect();
                if Self::took_budget(&mut bindings) {
                    Err(Error::Budget { query, limit: INFERENCE_BUDGET })
                } else {
                    Ok(true)
                }
            }
            Ok(_) => Ok(true),
        }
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

#[cfg(test)]
mod budget_tests {
    use super::*;

    fn engine_with(source: &str) -> PrologEngine {
        let mut engine = PrologEngine::new();
        engine.consult_module_str("probe", source.to_string()).unwrap();
        engine
    }

    /// The guarantee: a query RETURNS. Without the budget this test does not
    /// fail, it hangs the suite — which is why the control is in the same test
    /// rather than a separate one, so a budget set absurdly low can't pass by
    /// making everything an error.
    #[test]
    fn a_goal_that_never_ends_is_cut_off_rather_than_hanging() {
        let mut engine = engine_with("fact(a).\nspin :- spin.\n");

        assert!(engine.query_succeeds("fact(a).").expect("control"));
        assert_eq!(engine.query_all("fact(a).").expect("control").len(), 1);

        assert!(
            matches!(engine.query_succeeds("spin."), Err(Error::Budget { .. })),
            "a non-terminating goal must come back as Budget, not run forever"
        );
        assert!(matches!(engine.query_all("spin."), Err(Error::Budget { .. })));
    }

    /// The exact shape that took the host to 19 GB: a knowledge pack's own
    /// REPL, whose catch-all clause loops back through `read/1`. Written with
    /// domain-free names, because this is a property of Prolog and not of
    /// zoology.
    #[test]
    fn a_packs_command_loop_cannot_trap_the_process() {
        let mut engine = engine_with(
            "menu :- write('> '), read(C), handle(C).\n\
             handle(quit) :- !.\n\
             handle(C) :- write('unknown: '), write(C), nl, menu.\n",
        );
        assert!(matches!(engine.query_succeeds("menu."), Err(Error::Budget { .. })));
    }

    /// A budget that quietly shortened an enumeration would be worse than the
    /// hang: `resolve_subject` reads every solution, so a short read there
    /// attributes a fact to the wrong subject.
    #[test]
    fn bounding_a_query_does_not_change_its_answers() {
        let mut engine = engine_with(
            "n(1).\nn(2).\nn(3).\npair(a, 1).\npair(b, 2).\nonly(x).\n",
        );

        assert_eq!(engine.query_all("n(N).").expect("query").len(), 3);
        assert_eq!(engine.query_all("pair(K, V).").expect("query").len(), 2);
        // A ground query that succeeds, and one that fails.
        assert_eq!(engine.query_all("only(x).").expect("query").len(), 1);
        assert_eq!(engine.query_all("only(y).").expect("query").len(), 0);
        assert!(engine.query_succeeds("only(x).").expect("query"));
        assert!(!engine.query_succeeds("only(y).").expect("query"));

        // The caller's own variables survive the wrapper, and the budget
        // variable never leaks out into them.
        let solutions = engine.query_all("pair(K, V).").expect("query");
        for binding in &solutions {
            assert!(binding.contains_key("K") && binding.contains_key("V"));
            assert_eq!(binding.len(), 2, "no wrapper variable may reach a caller");
        }
    }

    /// `query_succeeds` used to take one answer and drop the query mid-flight.
    /// Under the wrapper that aborts the process inside Scryer's
    /// `unwind_trail` — a panic in a destructor, so not even catchable. It is
    /// only safe because `once/1` leaves nothing to abandon. Asking a goal
    /// with MANY solutions is what triggers it; a one-solution goal cannot.
    #[test]
    fn asking_whether_a_many_solution_goal_succeeds_does_not_abort() {
        let mut engine = engine_with("n(1).\nn(2).\nn(3).\nn(4).\nn(5).\n");
        for _ in 0..8 {
            assert!(engine.query_succeeds("n(N).").expect("query"));
        }
        // The machine is still usable afterwards.
        assert_eq!(engine.query_all("n(N).").expect("query").len(), 5);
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

/// Refuses text that reaches outside the knowledge (`safeguard.rs`).
pub(crate) fn guard(text: &str) -> Result<()> {
    match crate::safeguard::refusal(text) {
        Some(what) => Err(crate::Error::Refused { what }),
        None => Ok(()),
    }
}
