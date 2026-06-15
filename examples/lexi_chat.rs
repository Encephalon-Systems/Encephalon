//! Lexi, conversational.
//!
//! A small chat REPL built entirely on the `lexicon_grammaticae` library. It
//! shows how to drive Lexi's rule-based AI (`answer::reply`) over a real input
//! loop: every line becomes a turn, and Lexi answers questions, makes small
//! talk, reflects statements back, or critiques grammar.
//!
//! Run it with:
//!
//! ```text
//! cargo run --example lexi_chat
//! ```
//!
//! Optionally load the quarantined Burn grammaticality model (train it first
//! with `cargo run --example ml_grammar --features ml`):
//!
//! ```text
//! cargo run --example lexi_chat --features ml
//! ```
//!
//! With `--features ml`, each turn is also annotated with the learned model's
//! grammatical / ungrammatical verdict. Without it, this example and Lexi behave
//! exactly as before — the ML code is compiled out entirely.

use std::io::{self, BufRead, Write};

use colored::*;
use lexicon_grammaticae::{answer, init_patterns, Lexicon, Validator};

// Pull in the sealed model code only when the `ml` feature is active; src/lib.rs
// is never touched. See src/ml/mod.rs for the quarantine contract.
#[cfg(feature = "ml")]
#[path = "../src/ml/mod.rs"]
mod ml;

fn main() {
    // Build the lexicon and grammar, then a validator over them.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // Load the trained grammaticality model if present (ml feature only).
    #[cfg(feature = "ml")]
    let grammar_model = {
        let model = ml::train::load(ml::MODEL_PATH, ml::features::FEATURE_DIM);
        match &model {
            Some(_) => println!("(loaded grammar model from {}.bin)\n", ml::MODEL_PATH),
            None => println!(
                "(no grammar model yet — run: cargo run --example ml_grammar --features ml)\n"
            ),
        }
        model
    };

    println!("┌────────────────────────────────────────────────────┐");
    println!("│  Lexi — conversational grammar engine              │");
    println!("│  Ask a question, make small talk, or test a clause │");
    println!("│  Type 'quit' or Ctrl-D to leave.                   │");
    println!("└────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("{} ", "you  >".green().bold());
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF (Ctrl-D)
            Ok(_) => {}
            Err(_) => break,
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            println!("{} {}", "lexi >".magenta().bold(), "Goodbye!".cyan().bold());
            break;
        }

        let reply = answer::reply(&lexicon, &validator, input);
        print_reply(&reply);

        // Annotate the turn with the learned model's grammaticality verdict.
        #[cfg(feature = "ml")]
        if let Some(model) = grammar_model.as_ref() {
            let feats = ml::features::encode(&validator.get_tags(input));
            let pred = ml::train::predict(model, &[feats], ml::features::FEATURE_DIM);
            let verdict = if pred[0] == 1 { "grammatical" } else { "ungrammatical" };
            println!("       {}", format!("[grammar-model: {verdict}]").dimmed());
            println!();
        }
    }
}

/// Print a (possibly multi-line) reply with a "lexi >" prefix, indenting
/// continuation lines so multi-line facts stay readable.
fn print_reply(reply: &str) {
    let mut lines = reply.lines();
    if let Some(first) = lines.next() {
        println!("{} {}", "lexi >".magenta().bold(), first.cyan().bold());
        for line in lines {
            println!("       {}", line.cyan().bold());
        }
    }
    println!();
}
