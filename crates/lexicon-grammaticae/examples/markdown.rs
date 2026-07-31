// examples/markdown.rs - Read Markdown files into Lexicon Grammaticae.
//
// Run with:
//   cargo run --example markdown --features markdown -- <path-to-.md-or-dir>
//
// This is the ONLY place the quarantined `src/markdown/` module is compiled. It
// is pulled in via `#[path]` so the library (src/lib.rs) and binary
// (src/main.rs) are never modified, and the example is gated behind the
// `markdown` feature so a plain `cargo build` / `cargo test` never touches it.
//
// What it does: parse a Markdown file (or every *.md under a directory) into
// plain prose, split it into sentences, and hand those sentences to the engine's
// own Validator — letting Lexicon Grammaticae actually "read" a Markdown corpus.
// The reader is strictly read-only with respect to the engine.

// Pull in the sealed module without touching src/lib.rs.
#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)] // each example uses a different subset of the vendored module
mod markdown;

use std::path::Path;

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;

const DEFAULT_PATH: &str =
    "history_files/black_american_history/civil_rights/heros/martin_luther_king_jr.mdeb/book/Z97_bio.md";

fn main() {
    println!("== Lexicon Grammaticae: Markdown reader (quarantined) ==\n");

    let arg = std::env::args().nth(1);
    let path = arg.as_deref().unwrap_or(DEFAULT_PATH);
    let p = Path::new(path);

    if !p.exists() {
        eprintln!("Path not found: {path}");
        eprintln!("Usage: cargo run --example markdown --features markdown -- <path-to-.md-or-dir>");
        return;
    }

    if p.is_dir() {
        read_corpus(p);
    } else {
        read_single(p);
    }
}

/// Detailed view of one file, including a sample of engine verdicts.
fn read_single(path: &Path) {
    let doc = match markdown::read_file(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Could not read {}: {e}", path.display());
            return;
        }
    };

    println!("File:  {}", path.display());
    println!("Title: {}", doc.title.as_deref().unwrap_or("(none)"));
    if !doc.tags.is_empty() {
        println!("Tags:  {}", doc.tags.join(", "));
    }
    println!(
        "Read:  {} sentences, {} words\n",
        doc.sentences.len(),
        doc.word_count()
    );

    println!("First extracted sentences:");
    for s in doc.sentences.iter().take(6) {
        println!("  • {s}");
    }

    // Now let the engine actually read what we extracted.
    println!("\nLoading the engine to read the extracted sentences...");
    let validator = engine();
    let sample: Vec<&String> = doc.sentences.iter().take(12).collect();
    let mut valid = 0;
    println!("\nEngine verdicts (first {}):", sample.len());
    for s in &sample {
        let ok = validator.is_valid(s);
        if ok {
            valid += 1;
        }
        let mark = if ok { "valid  " } else { "invalid" };
        let shown = truncate(s, 70);
        println!("  [{mark}] {shown}");
    }
    println!(
        "\n{valid}/{} sampled sentences parsed as valid by the grammar engine.",
        sample.len()
    );
    println!(
        "(Prose from real books mixes fragments, names, and complex clauses, so a\n mixed verdict is expected — the point is that the engine can now ingest it.)"
    );
}

/// Aggregate view over a whole corpus directory.
fn read_corpus(dir: &Path) {
    let docs = match markdown::read_dir(dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Could not read {}: {e}", dir.display());
            return;
        }
    };

    if docs.is_empty() {
        println!("No *.md files found under {}", dir.display());
        return;
    }

    let mut total_sentences = 0;
    let mut total_words = 0;
    let mut all: Vec<&String> = Vec::new();
    println!("Reading {} Markdown files under {}:\n", docs.len(), dir.display());
    for (path, doc) in &docs {
        total_sentences += doc.sentences.len();
        total_words += doc.word_count();
        all.extend(doc.sentences.iter());
        let rel = path.strip_prefix(dir).unwrap_or(path);
        println!(
            "  {:>4} sentences  {:>6} words   {}",
            doc.sentences.len(),
            doc.word_count(),
            rel.display()
        );
    }
    println!(
        "\nTotal: {} files, {} sentences, {} words read from Markdown.",
        docs.len(),
        total_sentences,
        total_words
    );

    // Reading test: let the engine validate every extracted sentence and report
    // the pass rate, plus a sample of sentences it accepted and rejected.
    println!("\nLoading the engine to read the whole corpus...");
    let validator = engine();
    let mut valid = 0;
    // Stratify by length: headings/captions (< 6 words) vs full sentences, so a
    // pile of valid one-word headings doesn't inflate the prose pass rate.
    let (mut full_total, mut full_valid) = (0u32, 0u32);
    let mut accepted: Vec<&String> = Vec::new();
    let mut rejected: Vec<&String> = Vec::new();
    for s in &all {
        let is_full = s.split_whitespace().count() >= 6;
        let ok = validator.is_valid(s);
        if is_full {
            full_total += 1;
        }
        if ok {
            valid += 1;
            if is_full {
                full_valid += 1;
            }
            if accepted.len() < 10 {
                accepted.push(s);
            }
        } else if rejected.len() < 10 {
            rejected.push(s);
        }
    }
    let total = all.len().max(1);
    println!(
        "\n=== READING TEST ===\n{valid}/{} sentences ({:.1}%) parsed as valid by the grammar engine.",
        all.len(),
        100.0 * valid as f64 / total as f64
    );
    println!(
        "Full sentences (>= 6 words): {full_valid}/{full_total} ({:.1}%) valid.",
        100.0 * full_valid as f64 / full_total.max(1) as f64
    );
    println!("\nSample ACCEPTED sentences:");
    for s in &accepted {
        println!("  [valid]   {}", truncate(s, 76));
    }
    println!("\nSample REJECTED sentences:");
    for s in &rejected {
        println!("  [invalid] {}", truncate(s, 76));
    }
}

/// Build the engine (read-only) exactly as the other examples do.
fn engine() -> Validator<'static> {
    // Leak the lexicon so the Validator can borrow it for the program's life;
    // this is a short-lived example, so the one-time leak is harmless.
    let lexicon: &'static Lexicon = Box::leak(Box::new({
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        lex
    }));
    Validator::new(lexicon)
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max).collect();
        format!("{cut}…")
    }
}
