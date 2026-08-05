//! The blast radius of resolver rule 0-modfr, measured on real prose.
//!
//! The rule retags a clause-initial past-tagged word as an attributive modifier
//! when a noun follows it and the clause's finite verb comes later. The corpus
//! moved -2 when it landed, and `prose_scan gaps` prints its reject list as a
//! SAMPLE, so diffing two runs' printed lines cannot say which sentences those
//! were.
//!
//! This narrows the question instead of re-validating 3,567 sentences: select
//! the candidates by a test that does NOT depend on the rule being active — the
//! first word merely HAVING a past-verb reading in the lexicon — and validate
//! only those. The set is small, so a before/after run is seconds rather than
//! minutes, and the diff is an attribution.
//!
//!   cargo probe probe_modfr_impact -- history_files > after.txt
//!   git stash push -- crates/lexicon-grammaticae/src
//!   cargo probe probe_modfr_impact -- history_files > before.txt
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
            // Rule-INDEPENDENT candidacy: the opener has a past-verb reading at
            // all. Selecting on the resolved tag would change with the rule and
            // make the two runs incomparable.
            let opener_can_be_past = lexicon
                .words
                .get(&words[0])
                .is_some_and(|ts| ts.iter().any(|t| *t == WordType::VerbPast));
            if !opener_can_be_past {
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
