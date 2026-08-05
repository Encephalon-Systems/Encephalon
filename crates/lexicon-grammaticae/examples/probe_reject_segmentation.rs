//! How many corpus rejects are a SEGMENTATION problem?
//!
//! 687 all-known sentences still reject. The open question is whether the
//! engine is wrong about them or whether they were never sentences in the first
//! place — the markdown reader hands the validator whatever it decided a
//! sentence was, and a heading glued to the clause after it is not one.
//!
//! The method is the one that makes a probe a proof rather than a guess: apply
//! a transformation that changes ONLY segmentation, and count the rejects whose
//! verdict flips. A sentence that validates once re-cut, and whose words are
//! otherwise untouched, was rejected because of where its boundaries were.
//!
//! Four buckets, tried in order and reported separately:
//!
//!   SPLITS    — `utils::split_sentences` cuts it into several, and EVERY part
//!               validates. The reader under-segmented: this is two or more
//!               sentences that were judged as one.
//!   HEADING   — a capitalised run at the front, and dropping it leaves a
//!               sentence that validates. A markdown heading glued to the
//!               following prose, which is the reader's doing and not English.
//!   TRIM      — a leading or trailing fragment (a dangling quote, a stray
//!               clause after a dash or semicolon) whose removal validates the
//!               remainder.
//!   GRAMMAR   — nothing about the boundaries helps. These are the real
//!               residual: tagging or missing patterns.
//!
//! A bucket only counts when the REPAIRED text validates, so nothing lands in
//! SPLITS/HEADING/TRIM on the strength of looking odd.
//!
//! `cargo probe probe_reject_segmentation -- history_files 5000`

use lexicon_grammaticae::markdown;
use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator, WordType};
use std::path::Path;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "history_files".to_string());
    let maxval: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(5000);

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    let mut rejects: Vec<String> = Vec::new();
    let mut checked = 0usize;
    for (_p, doc) in &files {
        for s in &doc.sentences {
            if checked >= maxval {
                break;
            }
            // Same gate prose_scan uses: only sentences whose every token is
            // known, so a vocabulary gap is never mistaken for a grammar one.
            let (_, tags) = resolve_like_validator(&lexicon, s);
            if tags.iter().any(|t| *t == WordType::Unknown) {
                continue;
            }
            checked += 1;
            if !v.is_valid(s) {
                rejects.push(s.clone());
            }
        }
    }
    println!("{checked} all-known sentences, {} rejected\n", rejects.len());

    let (mut splits, mut heading, mut trim, mut grammar) = (0usize, 0usize, 0usize, 0usize);
    let mut examples: Vec<(&str, String, String)> = Vec::new();

    for s in &rejects {
        // ---- SPLITS: several sentences judged as one ----
        let parts = split_sentences(s);
        if parts.len() > 1 && parts.iter().all(|p| v.is_valid(p)) {
            splits += 1;
            if examples.iter().filter(|e| e.0 == "SPLITS").count() < 3 {
                examples.push(("SPLITS", s.clone(), parts.join(" || ")));
            }
            continue;
        }

        // ---- HEADING: a capitalised run glued to the front ----
        if let Some(rest) = strip_leading_heading(s) {
            if v.is_valid(&rest) {
                heading += 1;
                if examples.iter().filter(|e| e.0 == "HEADING").count() < 3 {
                    examples.push(("HEADING", s.clone(), rest));
                }
                continue;
            }
        }

        // ---- TRIM: a fragment hanging off one end ----
        if let Some(rest) = trim_edges(s, &v) {
            trim += 1;
            if examples.iter().filter(|e| e.0 == "TRIM").count() < 3 {
                examples.push(("TRIM", s.clone(), rest));
            }
            continue;
        }

        grammar += 1;
        if examples.iter().filter(|e| e.0 == "GRAMMAR").count() < 5 {
            examples.push(("GRAMMAR", s.clone(), String::new()));
        }
    }

    let total = rejects.len().max(1);
    let pct = |n: usize| 100.0 * n as f64 / total as f64;
    println!("=== how many rejects are about BOUNDARIES, not grammar ===");
    println!("  SPLITS   {splits:>4}  ({:.1}%)  several sentences judged as one", pct(splits));
    println!("  HEADING  {heading:>4}  ({:.1}%)  a heading glued to the prose after it", pct(heading));
    println!("  TRIM     {trim:>4}  ({:.1}%)  a fragment hanging off one end", pct(trim));
    println!("  GRAMMAR  {grammar:>4}  ({:.1}%)  boundaries are fine — tagging or patterns", pct(grammar));
    println!(
        "\n  segmentation-caused: {} of {} ({:.1}%)",
        splits + heading + trim,
        rejects.len(),
        pct(splits + heading + trim)
    );

    println!("\n=== examples ===");
    for (bucket, before, after) in &examples {
        println!("  [{bucket}] {}", clip(before, 96));
        if !after.is_empty() {
            println!("        -> {}", clip(after, 96));
        }
    }
}

/// Drop a leading run of capitalised words that is followed by what looks like
/// a fresh clause — the shape the markdown reader produces when a heading and
/// the paragraph under it end up on one line ("Ultimate Fate The SA leaders
/// were killed."). Returns None when there is no such run.
fn strip_leading_heading(s: &str) -> Option<String> {
    let words: Vec<&str> = s.split_whitespace().collect();
    if words.len() < 4 {
        return None;
    }
    // The run must start at the first word and be at least two words long, or
    // it is just an ordinary capitalised subject.
    let mut end = 0;
    while end < words.len()
        && words[end]
            .chars()
            .next()
            .is_some_and(|c| c.is_uppercase())
    {
        end += 1;
    }
    if !(2..words.len().saturating_sub(1)).contains(&end) {
        return None;
    }
    // Try every cut inside the run: the heading may end anywhere in it, since
    // the clause that follows can also open with a capitalised word.
    for cut in 1..end {
        let rest = words[cut..].join(" ");
        if rest.split_whitespace().count() >= 3 {
            return Some(rest);
        }
    }
    None
}

/// Remove a fragment from one end — a dangling opening quote, or a trailing
/// clause after a semicolon or dash — and return the remainder if it validates.
fn trim_edges(s: &str, v: &Validator) -> Option<String> {
    let mut candidates: Vec<String> = Vec::new();
    let cleaned = s.trim_start_matches(['"', '\u{201c}', '\'', '(', '-', '\u{2014}']).trim();
    if cleaned != s {
        candidates.push(cleaned.to_string());
    }
    for sep in [';', '\u{2014}', ':'] {
        if let Some((head, tail)) = s.split_once(sep) {
            let head = head.trim();
            let tail = tail.trim().trim_end_matches(['.', '!', '?']).trim();
            if head.split_whitespace().count() >= 3 {
                candidates.push(format!("{head}."));
            }
            if tail.split_whitespace().count() >= 3 {
                candidates.push(format!("{tail}."));
            }
        }
    }
    candidates.into_iter().find(|c| v.is_valid(c))
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_string()
    }
}
