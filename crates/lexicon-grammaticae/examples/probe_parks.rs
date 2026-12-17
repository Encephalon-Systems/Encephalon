// Throwaway: why does "Parks are open on Sunday." tag `parks` ProperNoun?
// Rule 0-pn is meant to decline when a plural verb follows and the word has a
// plural-noun reading. Print every fact that rule reads, for the case and its
// controls (a plural registered as such, a name with no plural reading).
use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, WordType};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    for w in ["parks", "park", "browns", "kings", "rose", "roses", "bills"] {
        println!(
            "{w:8} registered={:?} dynamic={:?} has_type(NounPl)={} has_type(ProperNoun)={}",
            lex.words.get(w), lex.get_type_dynamic(w),
            lex.has_type(w, &WordType::NounPl), lex.has_type(w, &WordType::ProperNoun)
        );
    }
    for s in [
        "Parks are open on Sunday.",
        "Parks refused to move.",
        "Kings are powerful.",
        "Roses are red.",
        "Bills are due.",
        "Dogs are loyal.",
    ] {
        let (words, tags) = resolve_like_validator(&lex, s);
        println!("{s:30} {:?}", words.iter().zip(&tags).collect::<Vec<_>>());
    }
}
