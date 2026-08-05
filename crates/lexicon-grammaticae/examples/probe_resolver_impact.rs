//! The blast radius of a resolver rule, measured on real prose.
//!
//! Built for rule 0-modfr and reused for 0-premod: both retag a clause-initial
//! word as an attributive modifier when a noun follows and the clause's finite
//! verb comes later. `prose_scan gaps` prints its reject list as a SAMPLE, so
//! diffing two runs' printed lines cannot say which sentences changed verdict.
//!
//! This narrows the question instead of re-validating 3,567 sentences: select
//! the candidates by a test that does NOT depend on the rule being active — the
//! first word merely HAVING the relevant readings in the lexicon — and validate
//! only those. The set is small, so a before/after run is seconds rather than
//! minutes, and the diff is an attribution rather than a guess.
//!
//!   cargo probe probe_resolver_impact -- history_files > after.txt
//!   git stash push -- crates/lexicon-grammaticae/src
//!   cargo probe probe_resolver_impact -- history_files > before.txt
//!   git stash pop
//!   diff before.txt after.txt

use lexicon_grammaticae::markdown;
use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator, WordType};
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".to_string());

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    let mut rows: Vec<String> = Vec::new();

    for (_p, doc) in &files {
        for s in &doc.sentences {
            let (words, tags) = resolve_like_validator(&lexicon, s);
            if words.len() < 3 || tags.iter().any(|t| *t == WordType::Unknown) {
                continue;
            }
            // Rule-INDEPENDENT candidacy: the opener merely HAS the readings
            // the rules arbitrate between. Selecting on the RESOLVED tag would
            // change with the rule and make the two runs incomparable — which
            // is the whole point of doing it this way.
            let has = |t: WordType| {
                lexicon.words.get(&words[0]).is_some_and(|ts| ts.iter().any(|x| *x == t))
            };
            let modfr = has(WordType::VerbPast);
            let premod = has(WordType::VerbBase) && has(WordType::Adjective);
            if !modfr && !premod {
                continue;
            }
            rows.push(format!(
                "{}  [{}/{:?}]  {}",
                if v.is_valid(s) { "VALID  " } else { "INVALID" },
                words[0],
                tags[0],
                s.replace('\n', " ")
            ));
        }
    }
    rows.sort();
    for r in &rows {
        println!("{r}");
    }
    eprintln!("{} candidate sentences", rows.len());
}
