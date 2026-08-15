//! Which arity-1 predicates in the pack DO NOT TERMINATE under an
//! unbound-variable query?
//!
//! `tools::resolve_subject` asks every candidate predicate `p(S).` with S
//! unbound, and `query_all` collects every solution into an uncapped Vec. A
//! predicate that recurses on an unbound argument therefore enumerates
//! forever and the Vec grows until the machine dies.
//!
//! Run one predicate per process, under `timeout`, so a non-terminating one
//! is reported as a timeout rather than taking the probe with it:
//!
//!     cargo run -p lexicon_enkyklios --example probe_unbounded -- <pred>
//!
//! With no argument it lists the arity-1 predicates and exits, so the caller
//! can drive the sweep.

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    let mut kb = lexicon_enkyklios::init(&root).expect("knowledge pack should load");

    let Some(name) = std::env::args().nth(1) else {
        for p in kb.predicates().iter().filter(|p| p.arity == 1) {
            println!("{}", p.name);
        }
        return;
    };

    let query = format!("{name}(S).");
    eprintln!("querying {query}");
    match kb.query_all(&query) {
        Ok(solutions) => println!("{name}/1 -> {} solution(s)", solutions.len()),
        Err(e) => println!("{name}/1 -> error: {e}"),
    }
}
