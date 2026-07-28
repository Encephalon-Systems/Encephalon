//! Lexi's conversational REPL, on the default feature set.
//!
//! This is the first entry point that actually uses all four knowledge modules
//! together — memory, concepts, reasoning and planning, via `answer::Mind` —
//! and, crucially, the first that PERSISTS. `reply_with_mind` existed but no
//! binary called it and nothing loaded or saved the store, so in practice
//! nothing survived a restart despite the plumbing being there.
//!
//! No Burn, no `ml` feature: the grammar engine and the four knowledge modules
//! are all on the main path, so this runs under a plain `cargo run`.
//!
//! PERSISTENCE. The store is read at start-up and written on exit, including
//! the `:quit` command and a clean EOF (so a piped session saves too). The path
//! is the first CLI argument, defaulting to `lexi_memory.tsv` in the working
//! directory — gitignored, since it is runtime state rather than source.
//!
//!   cargo run --release --example lexi_chat
//!   cargo run --release --example lexi_chat -- /tmp/my_memory.tsv
//!   printf 'remember that a gizmo is a dog\n:quit\n' | cargo run --release --example lexi_chat

use std::io::{self, BufRead, Write};

use lexicon_grammaticae::answer::{reply_with_mind, Context, Mind};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

const DEFAULT_STORE: &str = "lexi_memory.tsv";

fn main() {
    let store = std::env::args().nth(1).unwrap_or_else(|| DEFAULT_STORE.to_string());

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // A damaged or missing store must not stop the REPL starting — see the
    // robustness note in memory/store.rs. Report and carry on with an empty one.
    let mut mind = match Mind::load(&store) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("(couldn't read {store}: {e} — starting with an empty memory)");
            Mind::new()
        }
    };
    let mut ctx = Context::new();

    println!("Lexi — grammar engine + long-term memory, reasoning and planning.");
    println!("  memory: {} fact(s) from {store}", mind.memory().len());
    println!("  try: remember that a gizmo is a dog   ·   is a gizmo an animal?");
    println!("       what do a dog and a cat have in common?");
    println!("       :facts   :save   :quit\n");

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        match input {
            ":quit" | ":exit" => break,
            ":facts" => {
                let facts = mind.memory().facts();
                if facts.is_empty() {
                    println!("(nothing remembered yet)");
                } else {
                    for f in facts {
                        println!("  {}", f.to_sentence());
                    }
                }
                continue;
            }
            ":save" => {
                report_save(&mind, &store);
                continue;
            }
            _ => {}
        }

        println!("{}", reply_with_mind(&mut ctx, &mut mind, &lexicon, &validator, input));
        let _ = io::stdout().flush();
    }

    // Save on the way out, including on EOF, so a piped session persists too.
    report_save(&mind, &store);
}

fn report_save(mind: &Mind, store: &str) {
    match mind.save(store) {
        Ok(()) => println!("(saved {} fact(s) to {store})", mind.memory().len()),
        Err(e) => eprintln!("(couldn't save to {store}: {e})"),
    }
}
