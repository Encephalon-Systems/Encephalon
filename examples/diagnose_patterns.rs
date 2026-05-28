// examples/diagnose_patterns.rs - Run this to find problematic patterns

use lexicon_grammaticae::lexicon::{Lexicon, PatternPurpose};
use lexicon_grammaticae::patterns::init_patterns;

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    
    println!("=== PATTERN DIAGNOSTIC ===\n");
    
    // Find sentence patterns that start with problematic words
    let problematic_starts = ["so", "then", "as", "than", "thus", "hence", "still", "yet", "already", "just", "only", "even", "both", "either", "neither", "each", "every", "all", "most", "some", "any", "no", "none"];
    
    println!("Sentence patterns starting with conjunctions/adverbs/determiners that may be invalid:");
    for pattern in &lexicon.patterns {
        if pattern.purpose == PatternPurpose::Sentence {
            if let Some(first_slot) = pattern.slots.first() {
                let first_type = format!("{:?}", first_slot.word_type);
                // Check first slot type
                if first_type == "Adverb" || first_type == "Conjunction" || 
                   (first_type == "Determiner" && pattern.slots.len() < 2) {
                    println!("  {} - first slot: {}", pattern.name, first_type);
                    // Print the first few slots
                    let slots_str: Vec<String> = pattern.slots.iter().take(4)
                        .map(|s| format!("{:?}", s.word_type))
                        .collect();
                    println!("      slots: {}", slots_str.join(" -> "));
                }
            }
        }
    }
    
    println!("\nTotal sentence patterns: {}", 
        lexicon.patterns.iter().filter(|p| p.purpose == PatternPurpose::Sentence).count());
}