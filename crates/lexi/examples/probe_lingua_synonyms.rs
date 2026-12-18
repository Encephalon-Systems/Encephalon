// Which paraphrase words the engine's thesaurus can carry into Lingua's
// vocabulary, and by which edge (the word's own synonym list, or a vocabulary
// word listing it). Throwaway measurement for the Lingua translator.
use lexicon_grammaticae::Lexicon;

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    let model = lexi::lingua::model().expect("Lingua weights");
    let vocab: Vec<&str> = model.vocabulary().iter().map(String::as_str).collect();
    let words = std::env::args().skip(1).collect::<Vec<_>>();
    for w in &words {
        let types = lex.get_types(w).cloned().unwrap_or_default();
        let fwd: Vec<String> = lex.synonyms(w).into_iter().filter(|s| vocab.contains(&s.as_str())).collect();
        let back: Vec<&str> = vocab.iter().copied().filter(|v| lex.synonyms(v).iter().any(|s| s == w)).collect();
        println!("{w:12} {types:?}\n    fwd {fwd:?}  back {back:?}");
    }
}
