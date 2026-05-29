// patterns/mod.rs - Pattern coordinator

mod fragments;
mod copular;
mod negation;
mod questions;
mod progressive;
mod transitive;
mod passive;
mod complex;
mod possessive;
mod existential;
mod imperative;
mod comparative;
mod medical;
mod numbers;
mod relative_clauses;
mod cleft;
mod ellipsis;
mod exclamations;
mod correlative;
mod appositive;
mod parenthetical;
mod interjections;
mod errors;

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn init_patterns(lexicon: &mut Lexicon) {
    lexicon.patterns.clear();
    
    // Load all pattern modules
    fragments::load(lexicon);
    copular::load(lexicon);
    negation::load(lexicon);
    questions::load(lexicon);
    progressive::load(lexicon);
    transitive::load(lexicon);
    passive::load(lexicon);
    complex::load(lexicon);
    possessive::load(lexicon);
    existential::load(lexicon);
    imperative::load(lexicon);
    comparative::load(lexicon);
    medical::load(lexicon);
    numbers::load(lexicon);
    relative_clauses::load(lexicon);
    cleft::load(lexicon);
    ellipsis::load(lexicon);
    exclamations::load(lexicon);
    correlative::load(lexicon);
    appositive::load(lexicon);
    parenthetical::load(lexicon);
    interjections::load(lexicon);
    errors::load(lexicon);
    
    // Fix conditional patterns to be Fragments
    complex::fix_conditional_patterns(lexicon);
    
    println!("✓ Loaded {} patterns", lexicon.patterns.len());
}

pub fn show_patterns(lexicon: &crate::lexicon::Lexicon) {
    use colored::Colorize;
    
    println!("========================================");
    println!("PATTERNS ({} total)", lexicon.patterns.len());
    println!("========================================");
    
    let mut categories: std::collections::HashMap<String, Vec<&crate::lexicon::Pattern>> = std::collections::HashMap::new();
    
    for pattern in &lexicon.patterns {
        let category = pattern.name.split('_').next().unwrap_or("other").to_string();
        categories.entry(category).or_insert_with(Vec::new).push(pattern);
    }
    
    let mut sorted_categories: Vec<&String> = categories.keys().collect();
    sorted_categories.sort();
    
    for category in sorted_categories {
        if let Some(patterns) = categories.get(category) {
            println!("\n{}:", category.to_uppercase().cyan().bold());
            for pattern in patterns {
                let slot_str: Vec<String> = pattern.slots.iter().map(|s| {
                    let t = format!("{:?}", s.word_type);
                    if s.optional { format!("[{}?]", t) } else { t }
                }).collect();
                let purpose_marker = match pattern.purpose {
                    PatternPurpose::Fragment => " [FRAGMENT]".yellow(),
                    PatternPurpose::Question => " [QUESTION]".green(),
                    PatternPurpose::Negative => " [NEGATIVE]".red(),
                    _ => "".normal(),
                };
                println!("  • {}{}: {}", pattern.name, purpose_marker, slot_str.join(" "));
            }
        }
    }
    
    println!("\n{}", "💡 AGREEMENT RULES".bold());
    println!("   • I + am");
    println!("   • He/She/It + is");
    println!("   • You/We/They + are");
    println!("   • This/That + is");
    println!("   • These/Those + are");
    println!("   • Singular noun + is/was");
    println!("   • Plural noun + are/were");
    println!("   • I/He/She/It + was");
    println!("   • You/We/They + were");
    println!("   • Did + subject (short question)");
    println!("   • Did + subject + base verb (past questions)");
    println!("   • Subject + did + base verb (past with auxiliary)");
    println!("   • NOT negation: Subject + be + not, Subject + do/does + not");
    println!("   • Modal verbs (can, will, etc.) + base form for all subjects");
    println!("   • Imperatives: verb first (no subject)");
    println!("   • Existential: there + is/are + noun phrase");
    println!("   • Fragments: bare nouns, noun phrases, bare pronouns accepted");
    println!("   • Progressive: be + VerbIng for ongoing actions");
    println!("   • Passive: be + past participle");
    println!("   • Infinitives: to + base verb");
    println!("   • Gerunds: VerbIng as noun");
    println!("   • Conditionals: if... then...");
    println!();
}

// Helper functions for pattern modules
pub fn r(t: WordType) -> Slot { Slot::req(t) }
pub fn o(t: WordType) -> Slot { Slot::opt(t) }