//! Precision sweep for the predicate-nominal tier against real prose.
//!
//! A tier that licenses a REJECTION is only safe if it stays silent on ordinary
//! English, and a hand-written battery cannot establish that — it only contains
//! sentences I already thought of. This walks the corpus and prints every
//! sentence the tier flags. Each one is either a genuine catch or a false alarm
//! to be fixed by tightening a guard.
//!
//! Modelled on probe_recipient_corpus.rs, which is how the dative tier was
//! cleared before it shipped.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};
use std::fs;
use std::path::Path;

fn collect(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "md" || x == "txt") {
            if let Ok(text) = fs::read_to_string(&p) {
                for line in text.lines() {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') || line.starts_with('|') {
                        continue;
                    }
                    for s in line.split_inclusive(['.', '!', '?']) {
                        let s = s.trim();
                        if s.split_whitespace().count() >= 4 {
                            out.push(s.to_string());
                        }
                    }
                }
            }
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "history_files".to_string());
    let mut sentences = Vec::new();
    collect(Path::new(&dir), &mut sentences);
    println!("{} sentences from {dir}\n", sentences.len());

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // Only the predicate-nominal message shape, so the other tiers' verdicts
    // don't get counted here.
    let mine = |v: &String| v.contains("can't be") && v.contains("different kinds of thing")
        || v.contains("can't be") && v.contains(", and a ")
        || v.contains("can't be") && v.contains(", and an ");

    let mut flagged = 0;
    let mut copular = 0;
    for s in &sentences {
        // Only sentences with a copula can reach this tier at all; counting them
        // gives the rate a denominator.
        let lower = s.to_lowercase();
        if !lower.split_whitespace().any(|w| matches!(w, "is" | "are" | "was" | "were")) {
            continue;
        }
        copular += 1;
        let details = validator.validate(s);
        let Some(sense) = details.sense.as_ref() else { continue };
        let hits: Vec<&String> = sense.violations.iter().filter(|v| mine(v)).collect();
        if !hits.is_empty() {
            flagged += 1;
            println!("FLAGGED: {s}");
            for h in hits {
                println!("         {h}");
            }
        }
    }
    println!("\n{copular} copular sentences scanned, {flagged} flagged by the predicate-nominal tier");
}
