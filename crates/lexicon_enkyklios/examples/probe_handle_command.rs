//! Does a plain `query_succeeds` on the pack's REPL dispatcher return?
//!
//! `describe_subject`'s second loop asks EVERY arity-1 predicate whether it
//! holds of the subject, `handle_command/1` among them. That predicate is the
//! zoology pack's interactive command dispatcher: its catch-all clause ends in
//! `command_loop`, which is `write('> '), read(Command), handle_command(...)`.
//! Asking it as if it were a fact starts a REPL inside the process.
//!
//!     cargo run -p lexicon_enkyklios --example probe_handle_command -- lion

fn main() {
    let subject = std::env::args().nth(1).unwrap_or_else(|| "lion".to_string());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    let mut kb = lexicon_enkyklios::init(&root).expect("knowledge pack should load");

    // Control: an ordinary fact predicate, same call shape.
    println!("animal({subject}) -> {:?}", kb.query_succeeds(&format!("animal({subject}).")));
    println!("asking handle_command({subject}) — if this is the last line, it never returned");
    use std::io::Write;
    let _ = std::io::stdout().flush();
    println!(
        "handle_command({subject}) -> {:?}",
        kb.query_succeeds(&format!("handle_command({subject})."))
    );
}
