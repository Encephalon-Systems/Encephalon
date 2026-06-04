// examples/bench_match.rs - Micro-benchmark for pattern matching throughput.
// Throwaway; used to measure the resolve_sentence hoist (Lever A).

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use std::time::Instant;

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    println!("patterns loaded: {}", lexicon.patterns.len());

    let sentences = [
        "the cat sleeps",
        "she is happy",
        "the dogs run quickly",
        "where is the cat",
        "he does not sleep",
        "the man who arrived was tired",
        "they have eaten the food",
        "it was the dog that barked",
        "the quick brown fox",
        "i am ready",
    ];

    let validator = Validator::new(&lexicon);

    // Warmup
    for s in &sentences {
        let _ = validator.is_valid(s);
    }

    let iters = 2000;
    let start = Instant::now();
    let mut valid = 0usize;
    for _ in 0..iters {
        for s in &sentences {
            if validator.is_valid(s) {
                valid += 1;
            }
        }
    }
    let elapsed = start.elapsed();
    let total = iters * sentences.len();
    println!(
        "validated {} sentences in {:?} ({:.1} us/sentence), {} valid",
        total,
        elapsed,
        elapsed.as_micros() as f64 / total as f64,
        valid / iters
    );
}
