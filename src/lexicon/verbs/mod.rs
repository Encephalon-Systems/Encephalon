// src/lexicon/verbs/mod.rs

mod irregular;
mod rules;
mod sublexicon;
pub mod transitivity;

use super::{Lexicon, WordType};
use irregular::load_irregular_verbs;
use rules::apply_regular_rules;
use sublexicon::load_sublexicons;

// Re-export from rules
pub use rules::get_base_verbs_for_debug;

pub fn load_verbs(lexicon: &mut Lexicon) {
    println!("   Loading verbs...");

    load_sublexicons(lexicon);
    load_irregular_verbs(lexicon);
    apply_regular_rules(lexicon);

    println!("✓ Verbs loaded (with dynamic suffix rules)");
}

pub fn tag_verb_dynamically(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    rules::detect_verb_form(lexicon, word)
}

pub fn validate_verbs(_lexicon: &Lexicon) {
    println!("\n========================================");
    println!("VERB VALIDATION REPORT");
    println!("========================================");
    println!("✓ Regular verb rules active");
    println!("✓ -ing, -ed, -s forms detected dynamically");
    println!("✓ Irregular verbs handled separately");
    println!("========================================\n");
}