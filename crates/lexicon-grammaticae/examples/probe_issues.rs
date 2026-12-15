//! Throwaway: print each stdin line's verdict WITH the reasons the validator
//! gives — `grammar_issues`, the closest pattern, and any unknown words — to
//! judge what a reply could truthfully tell the user about a reject.
use std::io::Read;
use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    for line in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let d = validator.validate(line);
        println!("{:?} | {line}", d.result);
        if std::env::var_os("SHOW_MATCH").is_some() {
            println!("    tags: {:?}", d.tags);
            println!("    matched: {:?}", d.matched_patterns);
        }
        for issue in &d.grammar_issues {
            println!("    issue: {issue}");
        }
    }
}
