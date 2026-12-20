//! Every reject `prose_scan gaps` counts over a corpus (6–40 words, all words
//! known, not `Valid`), with the verdict kind, the reject reasons (a check that
//! fired) and the tags — the input to triage, not a sample.
//!
//!   cargo run --release -p lexicon_grammaticae --features markdown --example probe_corpus_rejects -- corpus
#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)]
mod markdown;

use lexicon_grammaticae::validator::{ValidationResult, Validator};
use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, WordType};

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "corpus".into());
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut files = markdown::read_dir(std::path::Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut n = 0;
    for (p, doc) in &files {
        for s in &doc.sentences {
            let (words, tags) = resolve_like_validator(&lex, s);
            if words.len() < 6 || words.len() > 40 || tags.iter().any(|t| matches!(t, WordType::Unknown)) {
                continue;
            }
            let d = v.validate(s);
            if matches!(d.result, ValidationResult::Valid) {
                continue;
            }
            n += 1;
            let kind = if d.grammar_issues.is_empty() { "NOMATCH" } else { "ISSUE" };
            let toks: Vec<String> = words.iter().zip(&tags).map(|(w, t)| format!("{w}/{t:?}")).collect();
            println!("{n:>3} {kind} [{}] {:?} {s}", p.file_name().unwrap().to_string_lossy(), d.result);
            for i in &d.grammar_issues {
                println!("      ! {i}");
            }
            println!("      {}", toks.join(" "));
        }
    }
}
