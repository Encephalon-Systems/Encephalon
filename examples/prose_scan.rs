// examples/prose_scan.rs - Fast corpus diagnostic.
//
//   cargo run --example prose_scan --features markdown -- history_files [maxval]
//
// VOCAB gaps use only the tagger (resolve_sentence) — no pattern matcher — so the
// whole corpus is swept cheaply: any word that tags Unknown is missing vocabulary,
// ranked by how many sentences it blocks. PATTERN gaps need the (heavy) validator,
// so we only run it on the first `maxval` all-known-word sentences (default 400):
// a rejected sentence whose every token is known is a grammar-pattern gap.

#[path = "../src/markdown/mod.rs"]
mod markdown;

use std::collections::BTreeMap;
use std::path::Path;

use lexicon_grammaticae::lexicon::{Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words};
use lexicon_grammaticae::validator::{Validator, ValidationResult};

fn engine() -> (&'static Lexicon, Validator<'static>) {
    let lexicon: &'static Lexicon = Box::leak(Box::new({
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        lex
    }));
    (lexicon, Validator::new(lexicon))
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".into());
    let mode = std::env::args().nth(2).unwrap_or_else(|| "gaps".into());
    let maxval: usize = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(400);

    let (lex, v) = engine();
    let mut files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));

    // AUDIT mode: walk files in order (arg4 = start index, arg3 = how many files)
    // and, per file, dump every rejected all-known sentence (>=6 words) with its
    // tag sequence — the per-file, per-sentence pattern-gap view. Page through the
    // corpus by advancing the start index.
    if mode == "audit" {
        let start: usize = std::env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let nfiles = maxval.max(1);
        for (p, doc) in files.iter().skip(start).take(nfiles) {
            let rel = p.strip_prefix(&path).unwrap_or(p);
            let mut rows: Vec<String> = Vec::new();
            for s in &doc.sentences {
                let words: Vec<String> = expand_contractions(split_words(&s.to_lowercase()));
                if words.len() < 6 || words.len() > 45 { continue; }
                let tags = lex.resolve_sentence(&words);
                if words.iter().zip(&tags).any(|(_, t)| matches!(t, WordType::Unknown)) { continue; }
                if matches!(v.validate(s).result, ValidationResult::Valid) { continue; }
                let toks: Vec<String> = words.iter().zip(&tags)
                    .map(|(w, t)| format!("{w}/{t:?}")).collect();
                rows.push(format!("   - {s}\n        {}", toks.join(" ")));
            }
            if !rows.is_empty() {
                println!("\n## [{}] {} ({} all-known rejects)", start, rel.display(), rows.len());
                for r in &rows { println!("{r}"); }
            }
        }
        return;
    }

    // METRIC mode: reproducible reading-test proxy. Validate every STRIDE-th
    // sentence across the whole corpus (all lengths, as the reading test does) so
    // the same subset can be re-measured before/after lexicon changes.
    if mode == "metric" {
        const STRIDE: usize = 6;
        let mut all: Vec<&String> = Vec::new();
        for (_p, doc) in &files { all.extend(doc.sentences.iter()); }
        let (mut tot, mut ok) = (0u32, 0u32);
        let (mut ftot, mut fok) = (0u32, 0u32);
        for (i, s) in all.iter().enumerate() {
            if i % STRIDE != 0 { continue; }
            let full = s.split_whitespace().count() >= 6;
            tot += 1;
            let valid = matches!(v.validate(s).result, ValidationResult::Valid);
            if full { ftot += 1; }
            if valid { ok += 1; if full { fok += 1; } }
        }
        println!("METRIC (stride {STRIDE}): {ok}/{tot} sampled sentences valid ({:.1}%); full(>=6w): {fok}/{ftot} ({:.1}%)",
            100.0 * ok as f32 / tot.max(1) as f32,
            100.0 * fok as f32 / ftot.max(1) as f32);
        return;
    }

    // BUCKETS mode: over a stride sample, classify each rejected all-known
    // sentence by a dominant structural feature so we know where the rejection
    // mass actually is (and thus which validator generalization pays off).
    if mode == "buckets" {
        let stride: usize = maxval.max(2); // reuse the 3rd arg as stride
        let STRIDE = stride;
        let mut all: Vec<&String> = Vec::new();
        for (_p, doc) in &files { all.extend(doc.sentences.iter()); }
        let mut tally: BTreeMap<&str, u32> = BTreeMap::new();
        let mut samples: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let (mut rej, mut rej_known) = (0u32, 0u32);
        for (i, s) in all.iter().enumerate() {
            if i % STRIDE != 0 { continue; }
            if s.split_whitespace().count() < 6 { continue; }
            if matches!(v.validate(s).result, ValidationResult::Valid) { continue; }
            rej += 1;
            let words: Vec<String> = expand_contractions(split_words(&s.to_lowercase()));
            let tags = lex.resolve_sentence(&words);
            if words.iter().zip(&tags).any(|(_, t)| matches!(t, WordType::Unknown)) { continue; }
            rej_known += 1;
            let lw = s.to_lowercase();
            let has = |p: &str| lw.contains(p);
            let cat = if s.contains(';') { "semicolon" }
                else if s.contains('"') || s.contains('\u{201c}') || s.contains('\u{201d}') { "quotes" }
                else if has(" which ") || has(" who ") || has(" whom ") || has(" whose ") || lw.contains(" that ") { "relative/that" }
                else if has(" and ") || has(" but ") || has(" or ") { "coordination" }
                else if s.matches(',').count() >= 2 { "multi-comma" }
                else if s.contains(',') { "one-comma" }
                else if words.iter().any(|w| w.chars().all(|c| c.is_ascii_digit()) && w.len() == 4) { "has-year" }
                else { "other" };
            *tally.entry(cat).or_default() += 1;
            let v = samples.entry(cat).or_default();
            if v.len() < 8 { v.push(s.to_string()); }
        }
        println!("BUCKETS (stride {STRIDE}): {rej} rejected full sentences, {rej_known} all-known\n");
        let mut rows: Vec<(&&str, &u32)> = tally.iter().collect();
        rows.sort_by(|a, b| b.1.cmp(a.1));
        for (cat, c) in &rows {
            println!("=== {cat}: {c} ===");
            for s in &samples[**cat] { println!("   - {s}"); }
            println!();
        }
        return;
    }

    let mut total = 0u32;
    let mut clean_known = 0u32; // sentences with every token known
    let mut vocab: BTreeMap<String, u32> = BTreeMap::new();

    // Pattern-gap probing (capped, validator is heavy).
    let mut validated = 0usize;
    let mut pat_valid = 0u32;
    let mut pat_samples: Vec<String> = Vec::new();

    for (_p, doc) in &files {
        for s in &doc.sentences {
            // Mirror Validator::validate normalization: lowercase, split off
            // punctuation, expand contractions — otherwise sentence-initial "The"
            // and trailing "1915." count as false unknowns.
            let words: Vec<String> = expand_contractions(split_words(&s.to_lowercase()));
            if words.len() < 6 || words.len() > 40 { continue; }
            total += 1;
            let tags = lex.resolve_sentence(&words);
            let unknown: Vec<&String> = words.iter().zip(tags.iter())
                .filter(|(_, t)| matches!(t, WordType::Unknown))
                .map(|(w, _)| w)
                .collect();
            if unknown.is_empty() {
                clean_known += 1;
                // Only fully-known sentences are candidates for pattern gaps.
                if validated < maxval {
                    validated += 1;
                    if matches!(v.validate(s).result, ValidationResult::Valid) {
                        pat_valid += 1;
                    } else if pat_samples.len() < 60 {
                        let toks: Vec<String> = words.iter().zip(tags.iter())
                            .map(|(w, t)| format!("{w}/{t:?}")).collect();
                        pat_samples.push(format!("{s}\n      {}", toks.join(" ")));
                    }
                }
            } else {
                for u in unknown {
                    let key: String = u.trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase();
                    if !key.is_empty() {
                        *vocab.entry(key).or_default() += 1;
                    }
                }
            }
        }
    }

    println!("\n=== CORPUS: {total} candidate sentences; {clean_known} have every token known ({:.0}%) ===",
        100.0 * clean_known as f32 / total.max(1) as f32);

    println!("\n=== VOCAB GAPS: {} distinct unknown words (top 140 by blocked sentences) ===", vocab.len());
    let mut rows: Vec<(&String, &u32)> = vocab.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (w, c) in rows.iter().take(140) {
        print!("{c:>3} {w:<16}");
        if (rows.iter().position(|r| r.0 == *w).unwrap() + 1) % 4 == 0 { println!(); }
    }
    println!();

    println!("\n=== PATTERN GAPS: of {validated} all-known sentences validated, {pat_valid} valid; {} rejected (sample) ===",
        validated as u32 - pat_valid);
    for s in &pat_samples {
        println!("   - {s}");
    }
}
