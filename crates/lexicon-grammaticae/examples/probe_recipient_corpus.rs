// Precision sweep for the recipient (dative) tier against real prose.
//
// A new selectional tier is only safe if it stays silent on ordinary English.
// This walks the corpus, validates each sentence, and prints every sentence the
// recipient check flags — each one is either a genuine catch or a false alarm to
// be fixed by trimming the verb list / widening the exempt fields.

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
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mut sentences = Vec::new();
    collect(Path::new("history_files"), &mut sentences);
    println!("corpus sentences: {}", sentences.len());

    // A dative verb has to be present for the tier to have anything to say;
    // pre-filtering keeps the sweep quick over the whole corpus.
    let cues = [
        "gave", "give", "gives", "given", "told", "tell", "tells", "sent", "send",
        "sends", "handed", "hand", "lent", "lend", "taught", "teach", "offered",
        "offer", "showed", "show", "shows", "shown", "promised", "promise", "wrote",
        "write", "writes", "read", "mailed", "granted", "grant", "awarded", "threw",
        "throw", "passed", "pass",
    ];

    let mut checked = 0;
    let mut flagged = 0;
    for s in &sentences {
        let lower = s.to_lowercase();
        if !cues.iter().any(|c| lower.split_whitespace().any(|w| w.trim_matches(|c: char| !c.is_alphabetic()) == *c)) {
            continue;
        }
        checked += 1;
        let d = v.validate(s);
        if let Some(sense) = &d.sense {
            for viol in &sense.violations {
                if viol.contains("isn't a receiver") {
                    flagged += 1;
                    println!("  FLAG: {s}\n        {viol}");
                }
            }
        }
    }
    println!("\ndative-cue sentences validated: {checked}; recipient flags: {flagged}");

    // EXPOSURE SWEEP, across every tier. Since Lexi now SPEAKS the sense
    // verdict ("That's grammatical, but it doesn't add up: ..."), any flag on
    // real published prose is a user-visible wrong answer, not merely a noisy
    // diagnostic line. This counts them so the exposure is a number.
    println!("\n=== whole-corpus sense exposure (every tier) ===");
    let mut valid = 0;
    let mut objections = 0;
    for s in &sentences {
        let d = v.validate(s);
        if !matches!(format!("{:?}", d.result).as_str(), "Valid" | "Warning") {
            continue;
        }
        valid += 1;
        if let Some(sense) = &d.sense {
            if !sense.plausible {
                objections += 1;
                println!("  OBJECTION: {s}\n             {:?}", sense.violations);
            }
        }
    }
    println!(
        "\n{objections} objection(s) over {valid} grammatical corpus sentences \
         ({:.3}%)",
        100.0 * objections as f64 / valid.max(1) as f64
    );
}
