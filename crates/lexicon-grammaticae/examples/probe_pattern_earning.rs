//! Which pattern MODULES earn their size?
//!
//! After deduplication the set is 104k patterns, and one module — `cf7`
//! (`clause_frames_extended7`) — is 76,000 of them, 73% of everything. Two more
//! systematic waves account for most of the rest. CLAUDE.md already records
//! that adding such a wave did not move the corpus by a single sentence, so the
//! question this asks is the reverse: what would REMOVING one cost?
//!
//! The measurement is coverage-by-attribution. For every sentence in the
//! corpus, record every pattern that matched it, then ask, per module: how many
//! sentences would stop validating if this module vanished — i.e. how many
//! matched ONLY patterns from it? A module with a high total but a SOLE count
//! of zero is pure redundancy, however many patterns it holds.
//!
//! This is evidence about THIS corpus, not proof about English. A module can
//! legitimately cover shapes the corpus never contains; the generated-corpus
//! ratchet is what speaks for those. So read a zero as "delete this and no
//! measured sentence changes verdict", not as "delete this".
//!
//! `cargo probe probe_pattern_earning -- history_files 1200`

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};
use std::collections::HashMap;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "history_files".to_string());
    let limit: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1200);

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);
    println!("{} patterns\n", lexicon.patterns.len());

    let sentences = collect(&dir, limit);
    println!("{} corpus sentences\n", sentences.len());

    // module -> (sentences it matched at all, sentences ONLY it matched)
    let mut total: HashMap<String, usize> = HashMap::new();
    let mut sole: HashMap<String, usize> = HashMap::new();
    let mut validated = 0usize;

    for s in &sentences {
        let d = validator.validate(s);
        if d.matched_patterns.is_empty() {
            continue;
        }
        validated += 1;
        let modules: Vec<String> = d
            .matched_patterns
            .iter()
            .map(|p| module_of(p).to_string())
            .collect();
        let mut distinct: Vec<&String> = modules.iter().collect();
        distinct.sort();
        distinct.dedup();
        for m in &distinct {
            *total.entry((*m).clone()).or_default() += 1;
        }
        if distinct.len() == 1 {
            *sole.entry(distinct[0].clone()).or_default() += 1;
        }
    }

    println!("{validated} of {} sentences matched something\n", sentences.len());

    // Pattern counts per module, so "size" can be set against "earnings".
    let mut size: HashMap<String, usize> = HashMap::new();
    for p in &lexicon.patterns {
        *size.entry(module_of(&p.name).to_string()).or_default() += 1;
    }

    let mut rows: Vec<(String, usize, usize, usize)> = size
        .iter()
        .map(|(m, n)| {
            (
                m.clone(),
                *n,
                *total.get(m).unwrap_or(&0),
                *sole.get(m).unwrap_or(&0),
            )
        })
        .collect();
    rows.sort_by_key(|(_, n, _, _)| std::cmp::Reverse(*n));

    println!("{:<14} {:>8} {:>8} {:>7}", "module", "patterns", "matched", "SOLE");
    for (m, n, t, s) in rows.iter().take(28) {
        println!("{m:<14} {n:>8} {t:>8} {s:>7}");
    }

    let dead: Vec<&(String, usize, usize, usize)> =
        rows.iter().filter(|(_, n, t, _)| *n > 200 && *t == 0).collect();
    let dead_patterns: usize = dead.iter().map(|(_, n, _, _)| n).sum();
    println!(
        "\n{} large module(s) matched NOTHING in this corpus, {} patterns:",
        dead.len(),
        dead_patterns
    );
    for (m, n, _, _) in &dead {
        println!("  {m:<14} {n}");
    }
}

/// The corpus is a tree of `*.mdeb/` directories, not a flat folder.
fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

/// The authoring module a pattern name came from — its prefix up to the first
/// underscore, which every module in this tree uses as its tag.
fn module_of(name: &str) -> &str {
    name.split('_').next().unwrap_or(name)
}

fn collect(dir: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut files = Vec::new();
    walk(std::path::Path::new(dir), &mut files);
    files.sort();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('|') {
                continue;
            }
            for s in lexicon_grammaticae::utils::split_sentences(line) {
                if s.split_whitespace().count() >= 3 && out.len() < limit {
                    out.push(s);
                }
            }
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}
