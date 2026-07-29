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
//! The store path is the first CLI argument, defaulting to `lexi_memory.md` in
//! the working directory — gitignored, being runtime state rather than source.
//!
//!   cargo run --release --example lexi_chat
//!   cargo run --release --example lexi_chat -- /tmp/my_memory.md
//!   printf 'remember that a gizmo is a dog\n:quit\n' | cargo run --release --example lexi_chat

use std::io::{self, BufRead, Write};

use colored::*;

use lexicon_grammaticae::answer::{phrase_fact, reply_with_mind, Context, Mind};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{ValidationResult, Validator};
use lexicon_grammaticae::Lexicon;

const DEFAULT_STORE: &str = "lexi_memory.md";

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
    println!("│  :facts · :sense · :save · :help  ·  quit to leave    │");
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

        // ":sense <sentence>" carries an argument, so it is matched by prefix
        // before the bare commands below.
        if let Some(rest) = input.strip_prefix(":sense") {
            let sentence = rest.trim();
            if sentence.is_empty() {
                println!("{}", "  usage: :sense <sentence>".dimmed());
                println!();
            } else {
                report_sense(&validator, sentence);
            }
            continue;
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
                        println!("  {}", phrase_fact(f).cyan());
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

/// Show both verdicts for a sentence separately: grammar first, then sense.
/// They are independent stages — a sentence can parse perfectly and still be
/// nonsense — and seeing them apart is the point of the command.
fn report_sense(validator: &Validator, sentence: &str) {
    let details = validator.validate(sentence);
    let grammar = match details.result {
        ValidationResult::Valid => "valid".green(),
        ValidationResult::Warning => "valid, with unfamiliar words".yellow(),
        ValidationResult::Error => "doesn't parse".red(),
    };
    println!("  {} {}", "grammar:".bold(), grammar);

    match &details.sense {
        // The checker is precision-first, so "no opinion" is its usual answer
        // and must not be dressed up as approval.
        None => println!("  {} {}", "sense:  ".bold(), "no opinion".dimmed()),
        Some(s) if s.plausible => println!("  {} {}", "sense:  ".bold(), "plausible".green()),
        Some(s) => {
            println!("  {} {}", "sense:  ".bold(), "implausible".red());
            for v in &s.violations {
                println!("    {} {}", "·".dimmed(), v.yellow());
            }
        }
    }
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
        ("A gizmo is a dog.", "just tell me — plain statements teach me too"),
        ("Gizmos are friendly.", "plural statements work"),
        ("remember that a gizmo is a dog", "or say it explicitly"),
        ("is a gizmo an animal?", "I'll reason, and show my working"),
        ("are dogs animals?", "plurals work too"),
        ("what do a dog and a cat have in common?", "I'll generalise"),
        ("how are a wheel and a vehicle related?", "I'll trace the connection"),
        ("how would you find out about a gizmo?", "I'll plan a route"),
        ("what do you know about gizmo?", "I'll recall"),
        ("forget about gizmo", "I'll drop it, and stop inferring from it"),
        ("my name is Joey", "I'll remember you"),
        (":sense The rock sleeps.", "grammar and sense, judged separately"),
    ] {
        println!("    {:<42} {}", example.cyan(), what.dimmed());
    }
    println!();
}
