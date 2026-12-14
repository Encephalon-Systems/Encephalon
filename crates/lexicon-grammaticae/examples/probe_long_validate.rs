//! Validation cost against input length. A multi-sentence passage handed to
//! `validate` as ONE input (periods are stripped by split_words) is a long
//! period-free word run; this times prefixes of one to see the growth.
//!
//!     cargo run --release -p lexicon_grammaticae --example probe_long_validate [N]
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

const STORY: &str = "Mary got the milk there. John moved to the bedroom. Sandra went back to the kitchen. Mary travelled to the hallway. John got the football there. John went to the hallway. John put down the football. Mary went to the garden. John went to the kitchen. Sandra travelled to the hallway. Daniel went to the hallway. Mary discarded the milk.";

fn main() {
    let max: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(12);
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let sentences: Vec<&str> = STORY.split_inclusive('.').map(str::trim).collect();
    for n in 1..=max.min(sentences.len()) {
        let text = sentences[..n].join(" ");
        let t = std::time::Instant::now();
        let r = v.validate(&text);
        println!("{n:>2} sentences {:>3} words {:>9.1} ms  {:?}",
            text.split_whitespace().count(), t.elapsed().as_secs_f64() * 1000.0, r.result);
    }
}
