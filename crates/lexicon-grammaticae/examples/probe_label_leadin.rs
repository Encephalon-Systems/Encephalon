//! A bold LABEL lead-in is glued to the prose that defines it.
//!
//! The corpus is full of definition lists:
//!
//!     - **Legitimized Terror:** Gave judicial cover to Nazi crimes, ...
//!       * **Mass Murderer:** In Warsaw, he became a direct killer, ...
//!
//! The label is a term and the prose is its definition — two texts, not one
//! sentence. The reader flattens them into "Legitimized Terror Gave judicial
//! cover to Nazi crimes", which is the shape that made resolver rules 0-modfr
//! and 0-premod look like they were manufacturing false accepts. They were not:
//! they correctly analyse a noun phrase followed by a predicate, and the READER
//! handed them a noun phrase followed by a predicate.
//!
//! The colon is destroyed before anything can see it. `inline()` ends with
//!
//!     .map(|w| w.trim_matches(':'))
//!
//! which was written to drop the stray colons wrapping a `:![image](p):` media
//! embed, and strips the colon off EVERY word in the corpus as a side effect.
//!
//! This probe measures the shape's frequency and the verdicts before the fix,
//! so the change can be attributed rather than asserted.
//!
//! `cargo probe probe_label_leadin`

use lexicon_grammaticae::markdown;
use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator, WordType};
use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".to_string());

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // Parse each RAW LINE on its own and ask what the reader made of it. An
    // earlier cut of this probe matched extracted sentences against a global
    // list of label texts with `starts_with`, and every ordinary sentence
    // beginning "Born ..." matched the label "Born" from some other file. The
    // numbers it printed were meaningless. Locality is the fix: the only honest
    // question is what the reader did with THIS line.
    let mut lines: Vec<String> = Vec::new();
    collect_label_lines(Path::new(&path), &mut lines);
    println!("{} raw lines carry a bold label lead-in\n", lines.len());

    let (mut glued, mut known, mut valid) = (0usize, 0usize, 0usize);
    let mut examples = Vec::new();
    for raw in &lines {
        let doc = markdown::parse(raw);
        let Some(first) = doc.sentences.first() else { continue };
        let Some(label) = label_of(raw) else { continue };
        // Glued when the produced sentence carries the label AND keeps going.
        if !(first.starts_with(&label) && first.trim_end().len() > label.len() + 1) {
            continue;
        }
        glued += 1;
        let (_, tags) = resolve_like_validator(&lexicon, first);
        if tags.iter().any(|t| *t == WordType::Unknown) {
            continue;
        }
        known += 1;
        let ok = v.is_valid(first);
        if ok {
            valid += 1;
        }
        if examples.len() < 8 {
            examples.push(format!(
                "  [{}] {:<26} | {}",
                if ok { "VALID  " } else { "INVALID" },
                clip(&label, 26),
                clip(first, 74)
            ));
        }
    }

    println!("=== sentences the reader GLUED to their label ===");
    println!("  {glued} glued, {known} all-known, {valid} of those VALID");
    println!(
        "\n  The {valid} valid ones are the false accepts: a label plus a predicate\n  \
         reads as a grammatical clause, and it is not one sentence.\n"
    );
    for e in &examples {
        println!("{e}");
    }
}

/// The label text of a `**Label:**` lead-in line, without the colon.
fn label_of(line: &str) -> Option<String> {
    let t = line.trim_start();
    let t = ["- ", "* ", "+ "]
        .iter()
        .find_map(|m| t.strip_prefix(m))
        .unwrap_or(t)
        .trim_start();
    let rest = t.strip_prefix("**")?;
    let end = rest.find("**")?;
    let label = rest[..end].trim().strip_suffix(':')?;
    (!label.is_empty()).then(|| label.to_string())
}

/// Every raw line in the corpus carrying a bold label lead-in.
fn collect_label_lines(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_label_lines(&p, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            let Ok(src) = std::fs::read_to_string(&p) else { continue };
            for line in src.lines() {
                if label_of(line).is_some() {
                    out.push(line.to_string());
                }
            }
        }
    }
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_string()
    }
}
