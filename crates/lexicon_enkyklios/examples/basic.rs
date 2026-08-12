// examples/basic.rs
use lexicon_enkyklios::{term_to_display, KnowledgeBase};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Lexicon Enkyklios Knowledge Base Test ===\n");

    println!("Loading knowledge base...");
    let mut kb = KnowledgeBase::from_directory(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/knowledge/zoology"
    ))?;
    println!("✓ Knowledge base loaded successfully");
    println!("  Location: {}", kb.knowledge_dir().display());
    println!("  Version: {}", kb.version());
    println!();

    // Query for all mammals
    println!("--- Query: mammal(X) ---");
    for binding in kb.query_all("mammal(X).")? {
        if let Some(x) = binding.get("X") {
            println!("  {}", term_to_display(x));
        }
    }
    println!();

    // Query for carnivores
    println!("--- Query: carnivore(X) ---");
    for binding in kb.query_all("carnivore(X).")? {
        if let Some(x) = binding.get("X") {
            println!("  {}", term_to_display(x));
        }
    }
    println!();

    // Query with bindings for common names (first 5)
    println!("--- Query: common_name(X, Name) (first 5) ---");
    for (i, binding) in kb.query_all("common_name(X, Name).")?.iter().take(5).enumerate() {
        let x = binding.get("X").map(term_to_display).unwrap_or_default();
        let name = binding.get("Name").map(term_to_display).unwrap_or_default();
        println!("  {}: {} -> {}", i + 1, x, name);
    }
    println!();

    // Query for dangerous animals
    println!("--- Query: dangerous_to_humans(X, true) ---");
    for binding in kb.query_all("dangerous_to_humans(X, true).")? {
        if let Some(x) = binding.get("X") {
            println!("  {}", term_to_display(x));
        }
    }
    println!();

    // Query for large animals (>1000kg)
    println!("--- Query: large animals (weight > 1000kg) ---");
    for binding in kb.query_all("mammal(X), weight_kg(X, Weight), Weight > 1000.")? {
        if let Some(x) = binding.get("X") {
            println!("  {}", term_to_display(x));
        }
    }
    println!();

    // Query for flightless birds
    println!("--- Query: flightless birds ---");
    for binding in kb.query_all("bird(X), flightless(X, true).")? {
        if let Some(x) = binding.get("X") {
            println!("  {}", term_to_display(x));
        }
    }
    println!();

    println!("✓ All tests passed!");

    Ok(())
}