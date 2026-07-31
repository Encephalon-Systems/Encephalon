use lexicon_grammaticae::lexicon::{Lexicon, WordType, thesaurus};
fn is_generic(def: &str) -> bool {
    let d = def.to_lowercase();
    d.starts_with("a kind of") || d.starts_with("a part of")
        || d == "an animal" || d == "a person" || d == "a place"
        || d == "an object" || d == "a thing" || d == "a feeling or emotion"
}
fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    let mut v = Vec::new();
    for (w, types) in lex.words.iter() {
        let w: &String = w;
        if w.len() < 3 || !w.chars().all(|c: char| c.is_ascii_lowercase()) { continue; }
        if types.first() != Some(&WordType::Adjective) { continue; }
        if thesaurus::define(w).iter().any(|(_, d)| !is_generic(d)) { continue; }
        v.push(w.clone());
    }
    v.sort(); v.dedup();
    for w in &v { println!("{}", w); }
    eprintln!("adj gaps: {}", v.len());
}
