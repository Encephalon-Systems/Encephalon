//! Why did a sentence get its verdict? Prints tags, the grammar issues a
//! reject check raised, and the patterns that matched — the first question to
//! settle when two sentences with identical-looking tags disagree.
//!
//!     cargo run --release -p lexicon_grammaticae --example probe_verdict -- "Is the dog big?" "Is he big?"
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    for s in std::env::args().skip(1) {
        let d = v.validate(&s);
        let tags: Vec<String> = d.words.iter().zip(&d.tags).map(|(w, t)| format!("{w}/{t:?}")).collect();
        println!("{s}  [{:?}] question={}", d.result, d.is_question);
        println!("    {}", tags.join(" "));
        println!("    issues:  {:?}", d.grammar_issues);
        println!("    matched: {:?}", d.matched_patterns.iter().take(4).collect::<Vec<_>>());
    }
}
