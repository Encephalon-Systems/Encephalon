//! Tab-separated turns per case. Gold answers never enter this process.
use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
use std::io;

fn main() -> io::Result<()> {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    for line in io::stdin().lines() {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut reply = String::new();
        for turn in line?.split('\t') {
            reply = reply_to_turn(&mut ctx, &mut mind, &lex, &validator, turn);
        }
        println!("QA\t{}", reply.replace(['\n', '\r', '\t'], " "));
    }
    Ok(())
}
