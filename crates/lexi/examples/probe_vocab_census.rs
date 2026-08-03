// What is actually IN the 32k vocabulary, and what does English reach?
//
// Distillation by codepoint range is a guess. This counts: every token is
// classified by script, and then the corpus + the engine's own lexicon are
// tokenized to see which ids ever fire. The distilled set comes from the
// counts, not from an assumption about what English needs.

use std::collections::{HashMap, HashSet};

use lexicon_grammaticae::{init_patterns, Lexicon, WordType};

fn classify(tok: &str) -> &'static str {
    let body = tok.trim_start_matches('\u{2581}');
    if body.is_empty() {
        return "marker-only";
    }
    if tok.starts_with('<') && tok.ends_with('>') {
        return "special";
    }
    // Llama byte-fallback tokens look like <0xE2>; caught above, but be safe.
    if body.chars().all(|c| c.is_ascii_alphabetic()) {
        return "ascii-alpha";
    }
    if body.chars().all(|c| c.is_ascii_digit()) {
        return "ascii-digit";
    }
    if body.chars().all(|c| c.is_ascii()) {
        return "ascii-other";
    }
    if body.chars().any(|c| {
        let u = c as u32;
        (0x4E00..=0x9FFF).contains(&u) || (0x3040..=0x30FF).contains(&u) || (0xAC00..=0xD7AF).contains(&u)
    }) {
        return "cjk";
    }
    if body.chars().any(|c| (0x0400..=0x04FF).contains(&(c as u32))) {
        return "cyrillic";
    }
    if body.chars().any(|c| {
        let u = c as u32;
        (0x0590..=0x05FF).contains(&u) || (0x0600..=0x06FF).contains(&u)
    }) {
        return "hebrew/arabic";
    }
    "other-non-ascii"
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "crates/lexi/weights/tinyllama.tokenizer.ron".into());
    let tok = match lexi::tokenizer::load(std::path::Path::new(&path)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no tokenizer at {path}: {e}");
            return;
        }
    };

    println!("=== vocabulary census: {} tokens ===", tok.len());
    let mut by_class: HashMap<&str, usize> = HashMap::new();
    for t in tok.vocab.keys() {
        *by_class.entry(classify(t)).or_default() += 1;
    }
    let mut classes: Vec<_> = by_class.into_iter().collect();
    classes.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (c, n) in &classes {
        println!("  {:<18} {:>6}  {:>5.1}%", c, n, *n as f64 / tok.len() as f64 * 100.0);
    }

    // ---- what fires on real English -------------------------------------
    let mut fired: HashSet<u32> = HashSet::new();
    let mut sentences = 0usize;
    let mut total_ids = 0usize;

    if let Ok(docs) = lexicon_grammaticae::markdown::read_dir(std::path::Path::new("history_files")) {
        for (_, doc) in &docs {
            for s in &doc.sentences {
                let ids = tok.encode(s);
                total_ids += ids.len();
                sentences += 1;
                fired.extend(ids);
            }
        }
    }
    println!("\n=== corpus: {sentences} sentences, {total_ids} tokens emitted ===");
    println!("  distinct ids used: {}", fired.len());

    // The engine's own vocabulary is the other half of "what English needs":
    // a tokenizer for THIS project must cover the words the lexicon knows.
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let mut lex_words = 0usize;
    for wt in [
        WordType::NounSg, WordType::NounPl, WordType::VerbBase, WordType::VerbPast,
        WordType::VerbIng, WordType::VerbSg, WordType::Adjective, WordType::Adverb,
    ] {
        for w in lex.list_words_by_type(&wt) {
            lex_words += 1;
            fired.extend(tok.encode(&w));
        }
    }
    println!("\n=== + {lex_words} lexicon words ===");
    println!("  distinct ids used overall: {}", fired.len());
    println!(
        "  UNUSED: {} ({:.1}% of the vocabulary never fires on English)",
        tok.len() - fired.len(),
        (tok.len() - fired.len()) as f64 / tok.len() as f64 * 100.0
    );
    if sentences > 0 {
        println!("\n  mean tokens/sentence: {:.2}", total_ids as f64 / sentences as f64);
    }
}
