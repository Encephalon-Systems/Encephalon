//! Lexi's conversational REPL, on the default feature set.
//!
//! The entry point that uses all four knowledge modules together — memory,
//! concepts, reasoning and planning, via `answer::Mind` — and the only one that
//! PERSISTS: the store is read at start-up and written on exit, so what Lexi is
//! told in one session is still known in the next.
//!
//! No Burn, no `ml` feature: the grammar engine and the four knowledge modules
//! are all on the main path, so this runs under a plain `cargo run`.
//!
//! The store path is the first CLI argument, defaulting to `lexi_memory.tsv` in
//! the working directory — gitignored, being runtime state rather than source.
//!
//!   cargo run --release --example lexi_chat
//!   cargo run --release --example lexi_chat -- /tmp/my_memory.tsv
//!   printf 'remember that a gizmo is a dog\n:quit\n' | cargo run --release --example lexi_chat

use std::io::{self, BufRead, Write};

use colored::*;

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
            println!("{}", format!("(couldn't read {store}: {e} — starting empty)").yellow());
            Mind::new()
        }
    };
    let mut ctx = Context::new();

    let remembered = mind.memory().len();
    println!(
        "{}",
        match remembered {
            0 => "(memory empty — anything you teach me will be here next time)".dimmed(),
            1 => "(1 fact remembered from last time)".dimmed(),
            n => format!("({n} facts remembered from last time)").dimmed(),
        }
    );

    println!();
    println!("┌───────────────────────────────────────────────────────┐");
    println!("│  Lexi — I check grammar, remember what you teach me,  │");
    println!("│  reason about it, and plan how I'd find things out    │");
    println!("│  :facts · :save · :help  ·  quit to leave             │");
    println!("└───────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("{} ", "you  >".green().bold());
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF (Ctrl-D) — still saves, see below.
            Ok(_) => {}
            Err(_) => break,
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            print_reply("Goodbye — I'll remember this next time.");
            break;
        }

        // Commands are dispatched BEFORE the conversational pipeline: ":facts"
        // is not a sentence, and letting the classifier see it would get it
        // answered as one.
        match input.to_lowercase().as_str() {
            ":facts" => {
                let facts = mind.memory().facts();
                if facts.is_empty() {
                    println!("{}", "(nothing remembered yet)".dimmed());
                } else {
                    for f in facts {
                        println!("  {}", f.to_sentence().cyan());
                    }
                }
                println!();
                continue;
            }
            ":save" => {
                report_save(&mind, &store);
                continue;
            }
            ":help" => {
                print_help();
                continue;
            }
            _ => {}
        }

        print_reply(&reply_with_mind(&mut ctx, &mut mind, &lexicon, &validator, input));
    }

    // Save on the way out, including on EOF, so a piped session persists too.
    report_save(&mind, &store);
}

fn print_reply(reply: &str) {
    println!("{} {}", "lexi >".magenta().bold(), reply.cyan().bold());
    println!();
}

fn report_save(mind: &Mind, store: &str) {
    match mind.save(store) {
        Ok(()) => println!(
            "{}",
            format!("(saved {} fact(s) to {store})", mind.memory().len()).dimmed()
        ),
        Err(e) => println!("{}", format!("(couldn't save to {store}: {e})").yellow()),
    }
}

fn print_help() {
    println!("{}", "  Things I understand:".bold());
    for (example, what) in [
        ("The cat sat on the mat.", "any sentence — I'll check its grammar"),
        ("remember that a gizmo is a dog", "teach me a fact"),
        ("is a gizmo an animal?", "I'll reason, and show my working"),
        ("are dogs animals?", "plurals work too"),
        ("what do a dog and a cat have in common?", "I'll generalise"),
        ("how are a wheel and a vehicle related?", "I'll trace the connection"),
        ("how would you find out about a gizmo?", "I'll plan a route"),
        ("what do you know about gizmo?", "I'll recall"),
        ("forget about gizmo", "I'll drop it, and stop inferring from it"),
        ("my name is Joey", "I'll remember you"),
    ] {
        println!("    {:<42} {}", example.cyan(), what.dimmed());
    }
    println!();
}
