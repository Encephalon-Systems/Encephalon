// examples/prose_diag.rs - Find missing vocabulary that blocks otherwise-valid
// sentences, file by file.
//
//   cargo run --example prose_diag --features markdown -- history_files
//
// For every rejected sentence that contains Unknown token(s), substitute the
// Unknown word(s) with a probe word of each part of speech. If the sentence then
// validates, the Unknown words are exactly the missing vocabulary and the
// successful probe reveals the POS they need. Output is grouped per file.

#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)] // each example uses a different subset of the vendored module
mod markdown;

use std::collections::BTreeMap;
use std::path::Path;

use lexicon_grammaticae::lexicon::{Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{Validator, ValidationResult};

fn engine() -> Validator<'static> {
    let lexicon: &'static Lexicon = Box::leak(Box::new({
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        lex
    }));
    Validator::new(lexicon)
}

fn is_valid(v: &Validator, s: &str) -> bool {
    matches!(v.validate(s).result, ValidationResult::Valid)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".into());

    if path == "val" {
        let v = engine();
        for s in std::env::args().skip(2) {
            let d = v.validate(&s);
            let toks: Vec<String> = d.words.iter().zip(d.tags.iter())
                .map(|(w, t)| format!("{w}[{t:?}]")).collect();
            println!("[{:?}] {}\n   {}", d.result, s, toks.join(" "));
        }
        return;
    }

    // Probe word per POS (each reliably tags as the named category).
    let probes: &[(&str, &str)] = &[
        ("Noun", "thing"),
        ("VerbPast", "walked"),
        ("VerbBase", "make"),
        ("Adjective", "good"),
        ("Adverb", "quickly"),
        ("Proper", "Lincoln"),
    ];

    let v = engine();
    let mut files: Vec<(std::path::PathBuf, markdown::Document)> =
        markdown::read_dir(Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));

    // word -> POS -> count (global, attributed per file in the listing).
    let mut found: BTreeMap<String, BTreeMap<&str, u32>> = BTreeMap::new();
    let mut file_hits = 0;

    for (p, doc) in &files {
        let rel = p.strip_prefix(&path).unwrap_or(p);
        let mut per_file: BTreeMap<String, &str> = BTreeMap::new();
        for s in &doc.sentences {
            if s.split_whitespace().count() < 6 { continue; }
            let d = v.validate(s);
            if matches!(d.result, ValidationResult::Valid) { continue; }
            // Collect the Unknown surface words.
            let unknowns: Vec<String> = d.words.iter().zip(d.tags.iter())
                .filter(|(_, t)| matches!(t, WordType::Unknown))
                .map(|(w, _)| w.clone())
                .collect();
            if unknowns.is_empty() || unknowns.len() > 3 { continue; }
            // Try each probe POS, replacing ALL unknown words uniformly.
            for (pos, probe) in probes {
                let patched: Vec<String> = d.words.iter().map(|w| {
                    if unknowns.contains(w) { probe.to_string() } else { w.clone() }
                }).collect();
                if is_valid(&v, &patched.join(" ")) {
                    for u in &unknowns {
                        per_file.insert(u.clone(), pos);
                        *found.entry(u.clone()).or_default().entry(pos).or_default() += 1;
                    }
                    break;
                }
            }
        }
        if !per_file.is_empty() {
            file_hits += 1;
            println!("\n## {}", rel.display());
            for (w, pos) in &per_file {
                println!("   {pos:<9} {w}");
            }
        }
    }

    println!("\n\n=== GLOBAL: missing-vocab words that unblock a sentence ({} files) ===", file_hits);
    // Sort by total count desc.
    let mut rows: Vec<(String, &str, u32)> = Vec::new();
    for (w, m) in &found {
        let (pos, c) = m.iter().max_by_key(|(_, c)| **c).unwrap();
        rows.push((w.clone(), pos, *c));
    }
    rows.sort_by(|a, b| b.2.cmp(&a.2));
    for (w, pos, c) in rows {
        println!("   {c:>4}  {pos:<9} {w}");
    }
}
