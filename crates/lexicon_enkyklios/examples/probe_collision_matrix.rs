//! WHEN do two packs' clauses for one predicate accumulate, and when does one
//! set get destroyed?
//!
//! `probe_pack_isolation.rs` answered this for the shipped shape — facts in a
//! file the entrypoint pulls in with `use_module/1` — and found it additive
//! with `multifile`, lossy without. But a synthetic pack with its facts written
//! straight into `main.pl` behaved differently, which means `multifile` is not
//! the whole rule.
//!
//! Two axes, because those are the two things that differ:
//!   WHERE  the clauses live — the entrypoint itself, or a use_module'd file.
//!          Enkyklios consults the entrypoint under a per-pack MODULE name, so
//!          this axis is really "inside a module or not".
//!   WHETHER both packs declare the predicate multifile.
//!
//! Prints, for each of the four cells, how many of the two packs' clauses a
//! bare top-level query can still see. 2 = additive, 1 = one pack's facts were
//! silently destroyed, 0 = neither is reachable.

use lexicon_enkyklios::KnowledgeBase;

fn main() {
    println!("clauses visible to a bare query (2 = additive, 1 = LOST, 0 = unreachable)\n");
    println!("  {:<22} {:>12} {:>12}", "clauses live in", "multifile", "no multifile");
    for in_entrypoint in [true, false] {
        let with = surviving(in_entrypoint, true);
        let without = surviving(in_entrypoint, false);
        println!(
            "  {:<22} {:>12} {:>12}",
            if in_entrypoint { "the entrypoint" } else { "a use_module'd file" },
            describe(with),
            describe(without)
        );
    }

    println!("\nThe shipped packs use the use_module'd-file shape, which is the row");
    println!("that matters for zoology + anatomy.");
}

fn describe(n: Option<usize>) -> String {
    match n {
        Some(n) => n.to_string(),
        None => "error".to_string(),
    }
}

/// Build two packs sharing `shared/2` and report how many clauses survive.
fn surviving(in_entrypoint: bool, multifile: bool) -> Option<usize> {
    let root = tempfile::tempdir().ok()?;
    let decl = if multifile { ":- multifile(shared/2).\n" } else { "" };

    for (pack, fact) in [("alpha", "shared(a, 1).\n"), ("beta", "shared(b, 2).\n")] {
        let dir = root.path().join(pack);
        std::fs::create_dir(&dir).ok()?;
        if in_entrypoint {
            std::fs::write(dir.join("main.pl"), format!("{decl}{fact}")).ok()?;
        } else {
            std::fs::write(dir.join("main.pl"), ":- use_module('facts.pl').\n").ok()?;
            std::fs::write(dir.join("facts.pl"), format!("{decl}{fact}")).ok()?;
        }
    }

    let mut kb = KnowledgeBase::from_directory(root.path()).ok()?;
    Some(kb.query_all("shared(S, _).").map(|rows| rows.len()).unwrap_or(0))
}
