// Distil a general tokenizer to English, and expand it with what English needs.
//
//   cargo run --release -p lexi --example distill_tokenizer
//   cargo run --release -p lexi --example distill_tokenizer -- <in.ron> <out.ron> [target]
//
// Evidence is the corpus plus the engine's own lexicon: a token survives if it
// fires on real English, and a word earns its own token by how many tokens it
// saves. Everything is reported, because a tokenizer you cannot measure is a
// tokenizer you cannot defend.

use lexi::tokenizer::{self, DistillOptions};
use lexicon_grammaticae::{init_patterns, Lexicon, WordType};

fn main() {
    let mut args = std::env::args().skip(1);
    let src = args.next().unwrap_or_else(|| "crates/lexi/weights/tinyllama.tokenizer.ron".into());
    let dst = args.next().unwrap_or_else(|| "crates/lexi/weights/english.tokenizer.ron".into());
    let target: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(20_000);

    let source = match tokenizer::load(std::path::Path::new(&src)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no tokenizer at {src}: {e}");
            return;
        }
    };
    println!("source: {} tokens, exact={}", source.len(), source.is_exact());

    // --- evidence ---------------------------------------------------------
    let mut sentences: Vec<String> = Vec::new();
    if let Ok(docs) = lexicon_grammaticae::markdown::read_dir(std::path::Path::new("history_files"))
    {
        for (_, doc) in docs {
            sentences.extend(doc.sentences);
        }
    }
    println!("corpus: {} sentences", sentences.len());

    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let mut words: Vec<String> = Vec::new();
    for wt in [
        WordType::NounSg, WordType::NounPl, WordType::VerbBase, WordType::VerbPast,
        WordType::VerbIng, WordType::VerbSg, WordType::Adjective, WordType::Adverb,
    ] {
        words.extend(lex.list_words_by_type(&wt));
    }
    println!("lexicon: {} word forms", words.len());

    // --- distil -----------------------------------------------------------
    let opts = DistillOptions { target_size: target, ..Default::default() };
    let (out, report) = tokenizer::distill(&source, &sentences, &words, &opts);

    println!("\n=== distillation ===");
    println!("  source            {:>7}", report.source_size);
    println!("  survived          {:>7}", report.survived);
    println!("  dropped           {:>7}  ({:.1}%)", report.dropped,
        report.dropped as f64 / report.source_size as f64 * 100.0);
    println!("  + morphemes       {:>7}", report.morphemes_added);
    println!("  + whole words     {:>7}", report.words_added);
    println!("  final             {:>7}  ({:.1}% of source)", report.final_size,
        report.final_size as f64 / report.source_size as f64 * 100.0);
    println!("\n  tokens/sentence   {:.2} -> {:.2}  ({:+.1}%)",
        report.tokens_per_sentence_before, report.tokens_per_sentence_after,
        -report.compression_gain() * 100.0);
    println!("  encoding is exact: {}", out.is_exact());

    // --- does it still work? ---------------------------------------------
    println!("\n=== round-trip and morphology ===");
    let mut broken = 0usize;
    for s in sentences.iter().take(2000) {
        if out.decode(&out.encode(s)) != *s {
            broken += 1;
        }
    }
    println!("  round-trip failures in 2000 sentences: {broken}");
    for w in ["walked", "nations", "enslaved", "quickly", "abolitionist", "unbelievable"] {
        let before: Vec<String> =
            source.encode(w).iter().filter_map(|i| source.token(*i)).map(String::from).collect();
        let after: Vec<String> =
            out.encode(w).iter().filter_map(|i| out.token(*i)).map(String::from).collect();
        println!("  {:<14} {:?} -> {:?}", w, before, after);
    }

    match tokenizer::save(&out, std::path::Path::new(&dst)) {
        Ok(()) => println!("\nwrote {dst}"),
        Err(e) => eprintln!("\ncannot write {dst}: {e}"),
    }
}
