//! Run a plain-text conversation through the REPL's deterministic engine.
//! Each invocation starts with fresh, in-memory state. One turn per line.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
use std::io;

fn main() -> io::Result<()> {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mind = Mind::new();
    for line in io::stdin().lines() {
        let line = line?;
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        println!("You: {input}");
        let reply = reply_with_mind(&mut ctx, &mut mind, &lex, &validator, input);
        println!("Lexi: {reply}");
    }
    Ok(())
}
