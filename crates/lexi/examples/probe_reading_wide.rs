//! Throwaway: fresh passages through the readers. Each passage is a fresh
//! Context/Mind. First passage is a CONTROL copied from tests/reading.rs.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let text = std::fs::read_to_string(std::env::args().nth(1).expect("file")).unwrap();
    // Blocks separated by blank lines: first line passage, rest "question | key,key".
    let (mut pass, mut total) = (0, 0);
    for block in text.split("\n\n") {
        let mut lines = block.lines().filter(|l| !l.trim().is_empty());
        let Some(story) = lines.next() else { continue };
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        println!("\n### {story}\n  -> {}", reply_with_mind(&mut ctx, &mut mind, &lex, &v, story).replace('\n', " / "));
        for l in lines {
            let (q, keys) = l.split_once('|').unwrap_or((l, ""));
            let a = reply_with_mind(&mut ctx, &mut mind, &lex, &v, q.trim());
            let ok = keys.split(',').map(str::trim).filter(|k| !k.is_empty())
                .all(|k| a.to_lowercase().contains(k));
            total += 1;
            if ok { pass += 1 }
            println!("  [{}] {} -> {}", if ok { "ok" } else { "XX" }, q.trim(), a.replace('\n', " / "));
        }
    }
    println!("\n{pass} / {total}");
}
