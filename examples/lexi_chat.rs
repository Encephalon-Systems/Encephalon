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

use std::io::{self, BufRead, Write};

use colored::*;
use lexicon_grammaticae::{answer, init_patterns, Lexicon, Validator};

fn main() {
    // Build the lexicon and grammar, then a validator over them.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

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
