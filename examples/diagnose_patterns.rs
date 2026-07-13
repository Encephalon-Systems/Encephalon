// examples/diagnose_patterns.rs - Comprehensive pattern diagnostic tool
// Run with: cargo run --example diagnose_patterns

use lexicon_grammaticae::lexicon::{Lexicon, PatternPurpose, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use std::collections::HashMap;

// Simple color handling without external dependencies
#[allow(dead_code)]
mod color {
    use std::fmt;
    
    pub struct Colored<'a> {
        text: &'a str,
        color: &'static str,
    }
    
    impl<'a> fmt::Display for Colored<'a> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}{}{}", self.color, self.text, "\x1b[0m")
        }
    }
    
    pub fn cyan(text: &str) -> Colored<'_> {
        Colored { text, color: "\x1b[36m" }
    }

    pub fn green(text: &str) -> Colored<'_> {
        Colored { text, color: "\x1b[32m" }
    }

    pub fn red(text: &str) -> Colored<'_> {
        Colored { text, color: "\x1b[31m" }
    }

    pub fn yellow(text: &str) -> Colored<'_> {
        Colored { text, color: "\x1b[33m" }
    }

    pub fn bold(text: &str) -> Colored<'_> {
        Colored { text, color: "\x1b[1m" }
    }

    pub fn dim(text: &str) -> Colored<'_> {
        Colored { text, color: "\x1b[2m" }
    }
}

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
enum IssueType {
    InvalidStart,
    SuspiciousSequence,
    TooShort,
    TooLong,
    InvalidEnding,
    MissingSubject,
    MissingVerb,
}

impl std::fmt::Display for IssueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueType::InvalidStart => write!(f, "INVALID_START"),
            IssueType::SuspiciousSequence => write!(f, "SUSPICIOUS_SEQUENCE"),
            IssueType::TooShort => write!(f, "TOO_SHORT"),
            IssueType::TooLong => write!(f, "TOO_LONG"),
            IssueType::InvalidEnding => write!(f, "INVALID_ENDING"),
            IssueType::MissingSubject => write!(f, "MISSING_SUBJECT"),
            IssueType::MissingVerb => write!(f, "MISSING_VERB"),
        }
    }
}

#[derive(Debug)]
struct PatternIssue {
    name: String,
    issue_type: IssueType,
    description: String,
}

#[derive(Debug)]
struct DiagnosticReport {
    total_patterns: usize,
    by_purpose: HashMap<String, usize>,
    by_first_slot: HashMap<String, usize>,
    by_last_slot: HashMap<String, usize>,
    duplicate_names: Vec<String>,
    problematic_starts: Vec<String>,
    patterns_with_unknown: Vec<String>,
    patterns_by_length: HashMap<usize, usize>,
    slot_type_frequency: HashMap<String, usize>,
    patterns_needing_review: Vec<PatternIssue>,
    error_count: usize,
    warning_count: usize,
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    
    let report = generate_report(&lexicon);
    print_report(&report);
    print_recommendations(&report);
}

fn generate_report(lexicon: &Lexicon) -> DiagnosticReport {
    let mut by_purpose: HashMap<String, usize> = HashMap::new();
    let mut by_first_slot: HashMap<String, usize> = HashMap::new();
    let mut by_last_slot: HashMap<String, usize> = HashMap::new();
    let mut duplicate_names: Vec<String> = Vec::new();
    let mut problematic_starts: Vec<String> = Vec::new();
    let mut patterns_with_unknown: Vec<String> = Vec::new();
    let mut patterns_by_length: HashMap<usize, usize> = HashMap::new();
    let mut slot_type_frequency: HashMap<String, usize> = HashMap::new();
    let mut patterns_needing_review: Vec<PatternIssue> = Vec::new();
    let mut error_count = 0;
    let mut warning_count = 0;
    
    let mut pattern_names: HashMap<String, usize> = HashMap::new();
    
    // Types that shouldn't start sentences (ERROR level)
    let error_first_types = vec![
        "Conjunction", "Auxiliary", "Preposition"
    ];
    
    // Types that are suspicious but sometimes valid (WARNING level)
    let warning_first_types = vec![
        "Adverb"
    ];
    
    // Types that shouldn't end sentences
    let invalid_endings = vec![
        "Determiner", "Conjunction", "Preposition", "Auxiliary", "VerbBe"
    ];
    
    // Suspicious slot sequences (ERROR level)
    let error_sequences = vec![
        vec!["VerbBe", "VerbBe"],  // "is is"
        vec!["VerbPl", "VerbPl"],  // "run run"  
        vec!["VerbSg", "VerbSg"],  // "runs runs"
        vec!["Determiner", "Determiner"],  // "the the"
    ];
    
    // Suspicious sequences (WARNING level)
    let warning_sequences = vec![
        vec!["Preposition", "Preposition"],  // "to to"
        vec!["Conjunction", "Conjunction"],  // "and and"
        vec!["Adverb", "Adverb"],  // "very very"
    ];
    
    for pattern in &lexicon.patterns {
        let purpose_str = format!("{:?}", pattern.purpose);
        
        // Count by purpose
        *by_purpose.entry(purpose_str).or_insert(0) += 1;
        
        // Check for duplicate names
        let count = pattern_names.entry(pattern.name.clone()).or_insert(0);
        *count += 1;
        
        // First slot analysis
        if let Some(first) = pattern.slots.first() {
            let first_type = format!("{:?}", first.word_type);
            *by_first_slot.entry(first_type.clone()).or_insert(0) += 1;
            
            // Check for invalid starts based on purpose
            if pattern.purpose == PatternPurpose::Sentence {
                if error_first_types.iter().any(|t| first_type == *t) {
                    problematic_starts.push(pattern.name.clone());
                    error_count += 1;
                    patterns_needing_review.push(PatternIssue {
                        name: pattern.name.clone(),
                        issue_type: IssueType::InvalidStart,
                        description: format!("Sentence pattern starts with {} (must start with Noun/Pronoun/Determiner)", first_type),
                    });
                } else if warning_first_types.iter().any(|t| first_type == *t) {
                    warning_count += 1;
                    patterns_needing_review.push(PatternIssue {
                        name: pattern.name.clone(),
                        issue_type: IssueType::InvalidStart,
                        description: format!("Sentence pattern starts with {} (adverb-first sentences are unusual)", first_type),
                    });
                }
            }
        }
        
        // Last slot analysis
        if let Some(last) = pattern.slots.last() {
            let last_type = format!("{:?}", last.word_type);
            *by_last_slot.entry(last_type.clone()).or_insert(0) += 1;
            
            // Sentences should not end with invalid types
            if pattern.purpose == PatternPurpose::Sentence {
                if invalid_endings.iter().any(|t| last_type == *t) {
                    error_count += 1;
                    patterns_needing_review.push(PatternIssue {
                        name: pattern.name.clone(),
                        issue_type: IssueType::InvalidEnding,
                        description: format!("Sentence pattern ends with {} (expected Noun/Adjective/Adverb/Number)", last_type),
                    });
                }
            }
        }
        
        // Check for missing subject in sentence patterns
        if pattern.purpose == PatternPurpose::Sentence {
            let has_subject = pattern.slots.iter().any(|s| {
                matches!(s.word_type,
                    WordType::NounSg | WordType::NounPl | WordType::PronounSubj | 
                    WordType::PronounSg3)
            });
            if !has_subject {
                error_count += 1;
                patterns_needing_review.push(PatternIssue {
                    name: pattern.name.clone(),
                    issue_type: IssueType::MissingSubject,
                    description: "Sentence pattern has no subject (noun or pronoun)".to_string(),
                });
            }
        }
        
        // Check for missing verb in sentence patterns
        if pattern.purpose == PatternPurpose::Sentence {
            let has_verb = pattern.slots.iter().any(|s| {
                matches!(s.word_type,
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbBe | WordType::VerbPast)
            });
            if !has_verb {
                error_count += 1;
                patterns_needing_review.push(PatternIssue {
                    name: pattern.name.clone(),
                    issue_type: IssueType::MissingVerb,
                    description: "Sentence pattern has no verb".to_string(),
                });
            }
        }
        
        // Check for unknown word types
        for slot in &pattern.slots {
            let slot_type = format!("{:?}", slot.word_type);
            *slot_type_frequency.entry(slot_type.clone()).or_insert(0) += 1;
            
            if slot_type == "Unknown" {
                patterns_with_unknown.push(pattern.name.clone());
                error_count += 1;
            }
        }
        
        // Pattern length distribution
        let length = pattern.slots.len();
        *patterns_by_length.entry(length).or_insert(0) += 1;
        
        // Check for very short or long patterns
        if length < 2 && pattern.purpose == PatternPurpose::Sentence {
            warning_count += 1;
            patterns_needing_review.push(PatternIssue {
                name: pattern.name.clone(),
                issue_type: IssueType::TooShort,
                description: "Sentence pattern has fewer than 2 slots".to_string(),
            });
        }
        
        if length > 15 {
            warning_count += 1;
            patterns_needing_review.push(PatternIssue {
                name: pattern.name.clone(),
                issue_type: IssueType::TooLong,
                description: format!("Pattern has {} slots (consider breaking down)", length),
            });
        }
        
        // Check for suspicious slot sequences
        let slot_types: Vec<String> = pattern.slots.iter()
            .map(|s| format!("{:?}", s.word_type))
            .collect();
        
        for seq in &error_sequences {
            if slot_types.windows(seq.len()).any(|w| w == *seq) {
                error_count += 1;
                patterns_needing_review.push(PatternIssue {
                    name: pattern.name.clone(),
                    issue_type: IssueType::SuspiciousSequence,
                    description: format!("Contains error-level sequence: {:?}", seq),
                });
                break;
            }
        }
        
        for seq in &warning_sequences {
            if slot_types.windows(seq.len()).any(|w| w == *seq) {
                warning_count += 1;
                patterns_needing_review.push(PatternIssue {
                    name: pattern.name.clone(),
                    issue_type: IssueType::SuspiciousSequence,
                    description: format!("Contains warning-level sequence: {:?}", seq),
                });
                break;
            }
        }
    }
    
    // Collect duplicate names as warnings
    for (name, count) in pattern_names {
        if count > 1 {
            duplicate_names.push(name);
            warning_count += count - 1;
        }
    }
    
    DiagnosticReport {
        total_patterns: lexicon.patterns.len(),
        by_purpose,
        by_first_slot,
        by_last_slot,
        duplicate_names,
        problematic_starts,
        patterns_with_unknown,
        patterns_by_length,
        slot_type_frequency,
        patterns_needing_review,
        error_count,
        warning_count,
    }
}

fn print_report(report: &DiagnosticReport) {
    println!();
    println!("╔════════════════════════════════════════════════════════════════════╗");
    println!("║                    PATTERN DIAGNOSTIC REPORT                       ║");
    println!("╚════════════════════════════════════════════════════════════════════╝");
    println!();
    
    // Summary
    println!("📊 SUMMARY");
    println!("   Total patterns: {}", report.total_patterns);
    
    if report.error_count == 0 { 
        println!("   ✅ Errors: {}", report.error_count);
    } else { 
        println!("   ❌ Errors: {}", report.error_count);
    }
    
    if report.warning_count == 0 { 
        println!("   ✅ Warnings: {}", report.warning_count);
    } else { 
        println!("   ⚠️  Warnings: {}", report.warning_count);
    }
    println!();
    
    // Patterns by purpose
    println!("🎯 PATTERNS BY PURPOSE");
    let mut purposes: Vec<(&String, &usize)> = report.by_purpose.iter().collect();
    purposes.sort_by(|a, b| b.1.cmp(a.1));
    for (purpose, count) in purposes {
        let percentage = (*count as f64 / report.total_patterns as f64) * 100.0;
        let bar_len = (percentage / 2.0) as usize;
        let bar = "█".repeat(bar_len.min(25));
        println!("   {}: {} ({:.1}%) {}", purpose, count, percentage, bar);
    }
    println!();
    
    // Most common slot types across all patterns
    println!("🧩 TOP SLOT TYPES");
    let mut slot_types: Vec<(&String, &usize)> = report.slot_type_frequency.iter().collect();
    slot_types.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    for (slot_type, count) in slot_types.iter().take(15) {
        println!("   {}: {}", slot_type, count);
    }
    println!();

    // Patterns by length
    println!("📏 PATTERNS BY LENGTH");
    let mut lengths: Vec<(&usize, &usize)> = report.patterns_by_length.iter().collect();
    lengths.sort_by(|a, b| b.0.cmp(a.0));
    for (length, count) in lengths.iter().take(15) {
        let bar_len = (**count as f64 / 20.0) as usize;
        let bar = "█".repeat(bar_len.min(40));
        println!("   {:>2} slots: {:>4} patterns {}", length, count, bar);
    }
    println!();
    
    // First slot distribution (top 10)
    println!("🎬 FIRST SLOT DISTRIBUTION (top 10)");
    let mut first_slots: Vec<(&String, &usize)> = report.by_first_slot.iter().collect();
    first_slots.sort_by(|a, b| b.1.cmp(a.1));
    for (slot, count) in first_slots.iter().take(10) {
        let percentage = (**count as f64 / report.total_patterns as f64) * 100.0;
        println!("   {}: {} ({:.1}%)", slot, count, percentage);
    }
    println!();
    
    // Last slot distribution
    println!("🏁 LAST SLOT DISTRIBUTION (top 10)");
    let mut last_slots: Vec<(&String, &usize)> = report.by_last_slot.iter().collect();
    last_slots.sort_by(|a, b| b.1.cmp(a.1));
    for (slot, count) in last_slots.iter().take(10) {
        let percentage = (**count as f64 / report.total_patterns as f64) * 100.0;
        println!("   {}: {} ({:.1}%)", slot, count, percentage);
    }
    println!();
    
    // Issues grouped by type
    if !report.patterns_needing_review.is_empty() {
        println!("⚠️  PATTERNS NEEDING REVIEW ({})", report.patterns_needing_review.len());
        
        // Group by issue type
        let mut by_issue: HashMap<String, Vec<&PatternIssue>> = HashMap::new();
        for issue in &report.patterns_needing_review {
            let issue_key = format!("{:?}", issue.issue_type);
            by_issue.entry(issue_key).or_insert_with(Vec::new).push(issue);
        }
        
        let mut issue_types: Vec<(&String, &Vec<&PatternIssue>)> = by_issue.iter().collect();
        issue_types.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
        
        for (issue_type, issues) in issue_types {
            let is_error = issue_type.contains("INVALID") || 
                           issue_type.contains("MISSING") ||
                           issue_type.contains("UNKNOWN");
            
            let prefix = if is_error { "❌" } else { "⚠️" };
            println!("\n   {} {} ({} patterns)", prefix, issue_type, issues.len());
            
            for issue in issues.iter().take(10) {
                println!("      • {}: {}", issue.name, issue.description);
            }
            if issues.len() > 10 {
                println!("      ... and {} more", issues.len() - 10);
            }
        }
        println!();
    }
    
    // Duplicates
    if !report.duplicate_names.is_empty() {
        println!("🔄 DUPLICATE PATTERN NAMES ({})", report.duplicate_names.len());
        for name in report.duplicate_names.iter().take(15) {
            println!("   • {}", name);
        }
        if report.duplicate_names.len() > 15 {
            println!("   ... and {} more", report.duplicate_names.len() - 15);
        }
        println!();
    }
    
    // Problematic starts summary
    if !report.problematic_starts.is_empty() {
        println!("⚠️  SENTENCE PATTERNS WITH SUSPICIOUS STARTS ({})", report.problematic_starts.len());
        println!("   (Sentence patterns starting with Conjunction/Auxiliary/Preposition/Adverb)");
        for name in report.problematic_starts.iter().take(15) {
            println!("   • {}", name);
        }
        if report.problematic_starts.len() > 15 {
            println!("   ... and {} more", report.problematic_starts.len() - 15);
        }
        println!();
    }
    
    // Patterns with Unknown
    if !report.patterns_with_unknown.is_empty() {
        println!("❓ PATTERNS WITH UNKNOWN WORD TYPES ({})", report.patterns_with_unknown.len());
        for name in report.patterns_with_unknown.iter().take(10) {
            println!("   • {}", name);
        }
        if report.patterns_with_unknown.len() > 10 {
            println!("   ... and {} more", report.patterns_with_unknown.len() - 10);
        }
        println!();
    }
}

fn print_recommendations(report: &DiagnosticReport) {
    println!("💡 RECOMMENDATIONS");
    
    // Get sentence count from purpose map
    let sentence_count = *report.by_purpose.get("Sentence").unwrap_or(&0);
    let sentence_percentage = (sentence_count as f64 / report.total_patterns as f64) * 100.0;
    
    if sentence_percentage < 40.0 {
        println!("   • Consider adding more sentence patterns (currently {:.1}%)", sentence_percentage);
    } else if sentence_percentage > 60.0 {
        println!("   • Good balance of sentence patterns ({:.1}%)", sentence_percentage);
    }
    
    // Check fragment patterns
    let fragment_count = *report.by_purpose.get("Fragment").unwrap_or(&0) +
                         *report.by_purpose.get("ValidFragment").unwrap_or(&0);
    if fragment_count < 100 {
        println!("   • Fragment patterns are low ({}) - consider adding more", fragment_count);
    }
    
    // Error handling recommendations
    if report.error_count > 0 {
        println!("   • ❌ {} errors found - fix these first", report.error_count);
        println!("     Focus on: invalid starts, invalid endings, missing subjects/verbs");
    }
    
    if report.warning_count > 0 {
        println!("   • ⚠️  {} warnings found - address after errors", report.warning_count);
    }
    
    // Check pattern length distribution
    let avg_length: f64 = report.patterns_by_length.iter()
        .map(|(len, count)| *len as f64 * *count as f64)
        .sum::<f64>() / report.total_patterns as f64;
    
    if avg_length > 8.0 {
        println!("   • Average pattern length is {:.1} slots - consider simplifying", avg_length);
    } else if avg_length < 4.0 {
        println!("   • Average pattern length is {:.1} slots - consider adding complexity", avg_length);
    } else {
        println!("   • Average pattern length is {:.1} slots - good balance", avg_length);
    }
    
    println!();
    println!("════════════════════════════════════════════════════════════════════");
    println!("  Run with: cargo run --example diagnose_patterns -- --verbose");
    println!("  (to see full pattern listings)");
    println!();
}

// Optional: Verbose mode with command-line argument parsing
#[allow(dead_code)]
fn print_verbose_patterns(lexicon: &Lexicon, filter: Option<&str>) {
    println!("\n📋 DETAILED PATTERN LISTING");
    
    let mut patterns: Vec<_> = lexicon.patterns.iter().collect();
    patterns.sort_by(|a, b| a.name.cmp(&b.name));
    
    let mut current_category = String::new();
    
    for pattern in patterns {
        let category = pattern.name.split('_').next().unwrap_or("other").to_string();
        
        if filter.is_none() || category.contains(filter.unwrap()) {
            if current_category != category {
                current_category = category.clone();
                println!("\n{}:", category.to_uppercase());
            }
            
            let slot_str: Vec<String> = pattern.slots.iter()
                .map(|s| format!("{:?}", s.word_type))
                .collect();
            
            let purpose_marker = match pattern.purpose {
                PatternPurpose::Sentence => "📝",
                PatternPurpose::Question => "❓",
                PatternPurpose::Negative => "🚫",
                PatternPurpose::EchoQuestion => "🔊",
                PatternPurpose::Fragment => "🔸",
                PatternPurpose::ValidFragment => "✓",
                PatternPurpose::Error => "⚠️",
            };
            
            let slots_display = slot_str.join(" ");
            if slots_display.len() > 80 {
                println!("   {} {}: [{}...]", purpose_marker, pattern.name, &slots_display[..77]);
            } else {
                println!("   {} {}: [{}]", purpose_marker, pattern.name, slots_display);
            }
        }
    }
}