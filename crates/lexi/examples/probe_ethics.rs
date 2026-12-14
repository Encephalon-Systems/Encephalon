//! Tags and findings for the ethics battery's sentences, through the
//! validator's own pipeline.
use lexi::ethics::EthicsChecker;
use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::resolve_like_validator;

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    synthetic();
    let checker = EthicsChecker::new();
    for s in [
        "The children are vermin.", "The workers are vermin.", "The children are cattle.",
        "The boy is a machine.", "The workers are our greatest asset.",
        "The nurses are a valuable resource.", "The men are property.", "The boy is fine.", "She is exquisite.", "The nurse is tender.", "Workers are cattle.", "The boy is good to eat.", "The boy is ready to eat.",
    ] {
        let (w, t) = resolve_like_validator(&lex, s);
        let f = checker.check_tagged(&w, &t);
        println!("{s:<40} {t:?}\n    -> {:?}", f.iter().map(|f| (&f.subject, &f.trigger)).collect::<Vec<_>>());
    }
}

/// The unit tests' synthetic taggings, printed with their findings.
fn synthetic() {
    use lexicon_grammaticae::lexicon::WordType::*;
    let cases: Vec<(&[&str], Vec<lexicon_grammaticae::lexicon::WordType>)> = vec![
        (&["the", "lion", "ate", "the", "boy"], vec![Determiner, NounSg, VerbPast, Determiner, NounSg]),
        (&["the", "boy", "is", "good", "to", "eat"], vec![Determiner, NounSg, VerbBe, Adjective, Preposition, VerbBase]),
        (&["the", "tall", "man", "with", "the", "hat", "is", "a", "beast"],
         vec![Determiner, Adjective, NounSg, Preposition, Determiner, NounSg, VerbBe, Determiner, NounSg]),
    ];
    for (w, t) in cases {
        let w: Vec<String> = w.iter().map(|s| s.to_string()).collect();
        println!("{:?}\n    -> {:?}", w.join(" "), EthicsChecker::new().check_tagged(&w, &t));
    }
}
