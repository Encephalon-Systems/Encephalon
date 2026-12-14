//! Print every lexicon reading of each word given — the first thing to check
//! when one spelling tags differently from its twin ("travelled"/"traveled").
use lexicon_grammaticae::{init_patterns, Lexicon};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    for w in std::env::args().skip(1) {
        println!("{w}: types={:?} dynamic={:?}", lex.get_types(&w), lex.get_type_dynamic(&w));
    }
}
