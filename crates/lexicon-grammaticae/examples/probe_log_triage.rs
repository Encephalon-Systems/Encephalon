//! Triage a validation log into families a pattern wave could actually close.
//!
//!   cargo probe probe_log_triage                  # logs/, all files
//!   cargo probe probe_log_triage -- logs/x.md 60  # one file, show 60 per bucket
//!
//! A log is a list of sentences, not a list of bugs. Most of a rejected batch is
//! not a pattern gap at all, and hand-picking from it produces a wave aimed at
//! whatever happened to be near the top. This sorts the INVALID rows into
//! buckets that say what would have to change:
//!
//!   UNKNOWN   — a word the lexicon does not have. Vocabulary, not grammar; per
//!               CLAUDE.md the residual gap here is German quotation vocabulary
//!               and legal citations, so these are not worth pattern work.
//!   ISSUE     — a reject CHECK fired and named a reason. Either the sentence is
//!               genuinely bad or that check is wrong; a pattern cannot help,
//!               because checks force a reject regardless of what matched.
//!   FRAGMENT  — no terminal punctuation and no finite verb: a heading. These
//!               SHOULD reject, and a wave that starts accepting them has broken
//!               something rather than fixed it.
//!   NOMATCH   — every word known, no check fired, still nothing matched. THIS
//!               is the pattern-shaped bucket, and the only one worth authoring
//!               against.
//!
//! Within NOMATCH the sentences are grouped by their TAG SEQUENCE, most common
//! first, so a shape that recurs twenty times is visible as one job rather than
//! twenty. Length is reported too: the long proper-noun-heavy narrative
//! sentences dominate every log here and are a different problem from the short
//! shapes a person actually types.

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator, WordType};
use std::collections::HashMap;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "logs".to_string());
    let show: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(25);

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    let all = collect(&path);
    // Long narrative prose is a different problem — multi-clause, appositive- and
    // proper-noun-heavy — and validating it dominates the runtime of this probe
    // (127k patterns against a 60-word sentence, ~900 times over). Cap the
    // length so the triage answers the question it is for: which SHORT shapes,
    // the kind a person actually types, recur often enough to author against.
    // Third argument raises the cap when the long tail is what you're after.
    let max_words: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(20);
    let sentences: Vec<String> = all
        .iter()
        .filter(|s| s.split_whitespace().count() <= max_words)
        .cloned()
        .collect();
    println!(
        "{} INVALID row(s) in {path}; {} are <= {max_words} words and triaged below\n",
        all.len(),
        sentences.len()
    );

    let mut unknown = Vec::new();
    let mut issue: Vec<(String, String)> = Vec::new();
    let mut fragment = Vec::new();
    let mut nomatch: Vec<(String, Vec<WordType>)> = Vec::new();
    let mut fixed = 0usize;

    for s in &sentences {
        // One validate per sentence, not one per question asked of it: the
        // first cut of this probe called is_valid and then validate and took
        // long enough to look hung.
        let d = validator.validate(s);
        if d.result == lexicon_grammaticae::ValidationResult::Valid {
            fixed += 1;
            continue;
        }
        let (words, tags) = resolve_like_validator(&lexicon, s);
        if tags.iter().any(|t| *t == WordType::Unknown) {
            let miss: Vec<&str> = words
                .iter()
                .zip(&tags)
                .filter(|(_, t)| **t == WordType::Unknown)
                .map(|(w, _)| w.as_str())
                .collect();
            unknown.push(format!("{} [{}]", trim(s), miss.join(", ")));
            continue;
        }
        if let Some(first) = d.grammar_issues.first() {
            issue.push((first.clone(), trim(s)));
            continue;
        }
        // A heading: no terminal punctuation and no finite verb anywhere.
        let finite = tags.iter().any(|t| {
            matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBe)
        });
        if !s.trim_end().ends_with(['.', '!', '?']) && !finite {
            fragment.push(trim(s));
            continue;
        }
        nomatch.push((trim(s), tags));
    }

    println!(
        "  already valid {fixed}  ·  UNKNOWN {}  ·  ISSUE {}  ·  FRAGMENT {}  ·  NOMATCH {}",
        unknown.len(),
        issue.len(),
        fragment.len(),
        nomatch.len()
    );

    // ---- ISSUE, by the reason the check gave --------------------------------
    println!("\n=== ISSUE — a reject check fired (a pattern cannot help) ===");
    for (reason, n, example) in tally(issue.iter().map(|(r, s)| (reason_key(r), s.clone()))) {
        println!("  {n:>4}  {reason:<44} e.g. {}", clip(&example, 70));
    }

    // ---- NOMATCH, by tag sequence -------------------------------------------
    println!("\n=== NOMATCH — every word known, no check fired: the pattern bucket ===");
    for (shape, n, example) in tally(nomatch.iter().map(|(s, t)| (tag_key(t), s.clone()))).into_iter().take(show) {
        println!("  {n:>4}  {shape}");
        println!("        {}", clip(&example, 100));
    }

    // Grouping by tag sequence finds the RECURRING shapes; most of the tail is
    // one-of-a-kind. Print the tail too, but only the entries that look like
    // sentences a person wrote — terminal punctuation, and short. A markdown
    // heading glued to the sentence after it ("Ultimate Fate The SA leaders
    // were killed…") is the reader's doing, not a grammar gap, and it is the
    // single commonest kind of noise in this bucket.
    println!("\n=== NOMATCH, sentence-shaped and short (author against these) ===");
    let mut candidates: Vec<&String> = nomatch
        .iter()
        .filter(|(s, t)| s.ends_with(['.', '!', '?']) && t.len() <= 14)
        .map(|(s, _)| s)
        .collect();
    candidates.sort();
    candidates.dedup();
    println!("  {} of {}\n", candidates.len(), nomatch.len());
    for s in candidates.iter().take(show * 4) {
        println!("        {s}");
    }

    println!("\n=== FRAGMENT — headings, which SHOULD reject ({}) ===", fragment.len());
    for s in fragment.iter().take(6) {
        println!("        {}", clip(s, 90));
    }

    println!("\n=== UNKNOWN — vocabulary, not grammar ({}) ===", unknown.len());
    for s in unknown.iter().take(6) {
        println!("        {}", clip(s, 90));
    }
}

/// Group (key, example) pairs by key, most frequent first.
fn tally(items: impl Iterator<Item = (String, String)>) -> Vec<(String, usize, String)> {
    let mut counts: HashMap<String, (usize, String)> = HashMap::new();
    for (k, example) in items {
        let e = counts.entry(k).or_insert((0, example));
        e.0 += 1;
    }
    let mut rows: Vec<(String, usize, String)> =
        counts.into_iter().map(|(k, (n, e))| (k, n, e)).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    rows
}

/// A check's message quotes the offending word; strip the quotes so two reports
/// of the same check collapse into one row.
fn reason_key(msg: &str) -> String {
    let mut out = String::new();
    let mut in_quote = false;
    for c in msg.chars() {
        match c {
            '\'' | '"' | '’' => {
                if !in_quote {
                    out.push_str("_");
                }
                in_quote = !in_quote;
            }
            _ if in_quote => {}
            _ => out.push(c),
        }
    }
    clip(out.trim(), 44)
}

fn tag_key(tags: &[WordType]) -> String {
    tags.iter().map(|t| format!("{t:?}")).collect::<Vec<_>>().join(" ")
}

fn trim(s: &str) -> String {
    s.trim().to_string()
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_string()
    }
}

/// Every INVALID row of every log under `path` (a file or a directory).
fn collect(path: &str) -> Vec<String> {
    let mut files = Vec::new();
    let p = std::path::Path::new(path);
    if p.is_dir() {
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                if e.path().extension().is_some_and(|x| x == "md") {
                    files.push(e.path());
                }
            }
        }
    } else {
        files.push(p.to_path_buf());
    }
    files.sort();

    let mut out = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for line in text.lines() {
            // | time | icon | INVALID | sentence |
            let cells: Vec<&str> = line.split('|').collect();
            if cells.len() < 5 || cells[3].trim() != "INVALID" {
                continue;
            }
            let s = cells[4..cells.len() - 1].join("|");
            let s = s.trim();
            if !s.is_empty() {
                out.push(s.to_string());
            }
        }
    }
    out
}
