//! Is the GPT-NeoX loader CORRECT, or merely loading?
//!
//! Every mistake this loader can make is silent. A wrong QKV split, a rotary
//! width of 64 instead of 16, a sequential residual where the model wants a
//! parallel one — none of them error, and all of them produce text that looks
//! like text. So the check has to be the OUTPUT, and it has to be output whose
//! correct continuation is not a matter of taste.
//!
//! Two batteries:
//!   1. GREEDY completions of prompts with one overwhelmingly likely ending. A
//!      410M model is not clever, but "The capital of France is" is not clever
//!      either. Garbage here means the weights are being read wrong.
//!   2. Determinism and cache honesty — the same prompt twice must give the
//!      same answer, and a fresh generation must not be coloured by the last
//!      one, which is what a KV cache that is never cleared would do.
//!
//!     cargo run --release -p lexi_test --example probe_gptneox

use lexi_test::gguf::GgufModel;
use lexi_test::model::LanguageModel;

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights/pythia");
    if !dir.is_dir() {
        println!("no weights/pythia — nothing to probe");
        return;
    }
    let model = match GgufModel::load(&dir) {
        Ok(m) => m,
        Err(e) => {
            println!("could not load: {e}");
            std::process::exit(1);
        }
    };
    println!("loaded: {} (arch {})\n", model.name(), model.architecture());

    // ---- 1. does it actually know anything? ---------------------------
    // Greedy (temperature 0), so the answer is the model's own maximum and
    // not a lucky sample.
    let prompts = [
        ("The capital of France is", "Paris"),
        ("1, 2, 3, 4, 5, 6,", "7"),
        ("The opposite of hot is", "cold"),
        ("Monday, Tuesday, Wednesday,", "Thursday"),
        ("water is made of hydrogen and", "oxygen"),
        ("The cat sat on the", "mat/floor/etc"),
    ];
    println!("{:<38} {:<14} {}", "prompt", "expected", "greedy continuation");
    let mut hits = 0;
    for (prompt, expected) in prompts {
        let got = model.complete(prompt, 0, 0.0).unwrap_or_else(|e| format!("<error: {e}>"));
        let got = got.lines().next().unwrap_or("").trim().to_string();
        let clipped: String = got.chars().take(46).collect();
        let hit = expected
            .split('/')
            .any(|w| got.to_lowercase().contains(&w.to_lowercase()));
        if hit {
            hits += 1;
        }
        println!(
            "{:<38} {:<14} {} {clipped:?}",
            prompt,
            expected,
            if hit { "OK " } else { "  ?" }
        );
    }
    println!("\n  {hits}/6 landed on the expected continuation");
    println!("  (garbage or 0/6 means the weights are being read wrong, not that");
    println!("   the model is small — 410M gets these.)\n");

    // ---- 2. is it deterministic, and is the cache cleared? -------------
    let a = model.complete("The capital of France is", 0, 0.0).unwrap_or_default();
    let b = model.complete("The capital of France is", 0, 0.0).unwrap_or_default();
    println!("same prompt twice, greedy: {}", if a == b { "identical — OK" } else { "DIFFERENT — kv cache is leaking between runs" });

    // A long unrelated prompt first, then the short one again: if the cache
    // is not cleared, the second answer changes.
    let _ = model.complete(
        "In a distant galaxy there was a very long and complicated story about \
         starships, and it went on for some time without reaching any point.",
        0,
        0.0,
    );
    let c = model.complete("The capital of France is", 0, 0.0).unwrap_or_default();
    println!("after an unrelated prompt: {}", if a == c { "unchanged — OK" } else { "CHANGED — stale kv cache" });
}
