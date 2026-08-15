//! WHAT does the model actually get told?
//!
//! `probe_precedence` reports which source answered. This prints the text
//! itself, which is the thing the model sees — and the gap between what the
//! knowledge base HOLDS and what the prompt CARRIES is where a grounded answer
//! goes wrong while looking grounded.

use lexi_test::{enkyklios, tools};

fn main() {
    let zoo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../lexicon_enkyklios/knowledge");
    let mut kb = Some(enkyklios::engine(&zoo).expect("kb"));
    let lexicon = lexi_test::engine();

    for q in [
        "What is a gray wolf?",
        "What is a lion?",
        "What family is a gray wolf in?",
        "What is the scientific name of a gray wolf?",
    ] {
        println!("\n=== {q}");
        match tools::consult_with_enkyklios(&lexicon, &mut kb, q) {
            Some(c) => {
                println!("  source : {}", c.source.screen_label());
                println!("  answer : {}", c.answer);
                println!("  prompt : {:?}", c.as_prompt_block());
            }
            None => println!("  (nothing consulted — the model is on its own)"),
        }
    }

    // What the pack actually holds about the same subject, for comparison.
    println!("\n=== what the KB HOLDS about gray_wolf (a sample)");
    if let Some(kb) = kb.as_mut() {
        for pred in ["family_name", "scientific_name", "diet_type", "order_name"] {
            let q = format!("{pred}(gray_wolf, V).");
            let got = kb
                .query_all(&q)
                .ok()
                .and_then(|s| {
                    s.first()
                        .and_then(|b| b.get("V").map(lexicon_enkyklios::term_to_display))
                })
                .unwrap_or_else(|| "(none)".into());
            println!("  {pred:<18} {got}");
        }
    }
}
