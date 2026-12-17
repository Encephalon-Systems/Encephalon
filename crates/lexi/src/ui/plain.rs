//! The line REPL: prompt, read a line, print the answer.
//!
//! Used whenever stdin or stdout is not a terminal (a piped session, the
//! `tests/hybrid.rs` harness) or with `--plain`. Its output format is what the
//! tests read — every reply on a line beginning `lexi > ` — so keep it.

use std::io::{self, BufRead, Write};

use colored::*;

use super::out::{Entry, Line, Tone};
use super::session::Session;

pub fn run(session: &mut Session) {
    for entry in session.greeting() {
        print_greeting_note(&entry);
    }
    println!("┌───────────────────────────────────────────────────────┐");
    println!("│  Lexi — I check grammar, remember what you teach me,  │");
    println!("│  reason about it, and plan how I'd find things out    │");
    println!("│  :facts · :sense · :know · :element · :particle       │");
    println!("│  :save · :help  ·  quit to leave                      │");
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
        let outcome = session.handle(&line);
        for entry in &outcome.entries {
            print_entry(entry);
        }
        if outcome.quit {
            break;
        }
    }

    for entry in session.finish() {
        print_entry(&entry);
    }
}

fn print_greeting_note(entry: &Entry) {
    if let Entry::Note(text, tone) = entry {
        println!("{}", paint(text, *tone));
    }
}

pub fn print_entry(entry: &Entry) {
    match entry {
        Entry::Reply(text) => {
            println!("{} {}", "lexi >".magenta().bold(), text.cyan().bold());
            println!();
        }
        Entry::Aside(text) => println!("       {}", text.dimmed()),
        Entry::Detail(lines) => {
            for l in lines {
                println!("  {}", render(l));
            }
            println!();
        }
        Entry::Note(text, tone) => println!("{}", paint(text, *tone)),
    }
}

fn render(line: &Line) -> String {
    line.iter().map(|s| paint(&s.text, s.tone).to_string()).collect()
}

fn paint(text: &str, tone: Tone) -> ColoredString {
    match tone {
        Tone::Plain => text.normal(),
        Tone::Dim => text.dimmed(),
        Tone::Bold => text.bold(),
        Tone::Accent => text.cyan(),
        Tone::Heading => text.cyan().bold(),
        Tone::Good | Tone::Symbol => text.green(),
        Tone::Warn => text.yellow(),
        Tone::Bad => text.red(),
    }
}
