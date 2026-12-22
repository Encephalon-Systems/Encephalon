//! Oracle for the Eternity Edition's Ada port of Sermo (eternity/sermo).
//!
//!     cargo run --release -p lexi --example eternity_sermo -- <sermo.bin> <cases.tsv>
//!
//! Each case line is `input` or `previous<TAB>input`; a line starting with
//! `tok<TAB>` is a tokenizer-only case. For each, prints the token ids, the
//! ten likeliest next tokens after the prompt, Lexi's beam replies (width 4,
//! 32 tokens, as answer::sermo_reply) and scores of fixed replies. Floats are
//! printed as their f32 bits, so the Ada runtime's output must match exactly.
use lexi::sermo::Model;

const SCORED: [&str; 4] = ["That sounds lovely.", "What do you like to do?", "I'm sorry to hear that.", "Hello!"];

fn bits(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}

fn ids(v: &[u32]) -> String {
    v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" ")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = Model::load(std::path::Path::new(&args[1])).expect("weights");
    let cases = std::fs::read_to_string(&args[2]).expect("cases");
    for line in cases.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(text) = line.strip_prefix("tok\t") {
            let enc = model.vocab.encode(text);
            println!("tok {}", ids(&enc));
            println!("dec {}", model.vocab.decode(&enc));
            continue;
        }
        let (previous, input) = match line.split_once('\t') {
            Some((p, i)) => (Some(p), i),
            None => (None, line),
        };
        let prompt = model.prompt(previous, input);
        println!("case {line}");
        println!("ids {}", ids(&prompt));
        let (_, next) = model.prefill(&prompt).expect("prefill");
        let mut ranked: Vec<(usize, f32)> = next.iter().copied().enumerate().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let top: Vec<String> = ranked.iter().take(10).map(|(i, l)| format!("{i}:{}", bits(*l))).collect();
        println!("top {}", top.join(" "));
        for c in model.replies(&prompt, 4, 32) {
            println!("reply {} {}", bits(c.score), c.text);
        }
        for (r, s) in SCORED.iter().zip(model.score_all(&prompt, &SCORED).expect("score")) {
            println!("score {} {r}", bits(s));
        }
    }
}
