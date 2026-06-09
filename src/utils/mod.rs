// src/utils/mod.rs - Utility functions for the grammar system

use colored::Colorize;
use std::io::Write;

mod log;
pub use log::ValidationLogger;

/// Split a sentence into words (handles punctuation)
pub fn split_words(sentence: &str) -> Vec<String> {
    sentence
        .split_whitespace()
        .map(|word| {
            // Keep the possessive clitic "'s" as an intact token; for everything
            // else strip surrounding punctuation (including stray apostrophes).
            if word == "'s" {
                return word.to_string();
            }
            word.trim_matches(&[',', '.', '!', '?', ';', ':', '"', '\'', '(', ')'][..])
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Convert a string to lowercase for consistent processing
pub fn downcase_atom(s: &str) -> String {
    s.to_lowercase()
}

/// Capitalize the first letter of a string
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => s.to_string(),
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.extend(chars);
            result
        }
    }
}

/// Fix article usage (a/an) based on the following word's sound
/// Converts "a apple" → "an apple" and "an cat" → "a cat"
pub fn fix_articles(sentence: &str) -> String {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut result = Vec::new();
    let mut i = 0;
    
    while i < words.len() {
        let word = words[i];
        
        // Check for "a" followed by a vowel sound
        if word.to_lowercase() == "a" && i + 1 < words.len() {
            let next_word = words[i + 1];
            if starts_with_vowel_sound(next_word) {
                result.push("an".to_string());
                i += 1;
                continue;
            }
        }
        
        // Check for "an" followed by a consonant sound
        if word.to_lowercase() == "an" && i + 1 < words.len() {
            let next_word = words[i + 1];
            if !starts_with_vowel_sound(next_word) {
                result.push("a".to_string());
                i += 1;
                continue;
            }
        }
        
        result.push(word.to_string());
        i += 1;
    }
    
    result.join(" ")
}

/// Check if a word starts with a vowel sound (for a/an rule)
fn starts_with_vowel_sound(word: &str) -> bool {
    let lower = word.to_lowercase();
    let first_char = lower.chars().next().unwrap_or(' ');
    
    // Vowel letters
    if matches!(first_char, 'a' | 'e' | 'i' | 'o' | 'u') {
        return true;
    }
    
    // Silent 'h' cases (hour, honor, honest, heir)
    if lower.starts_with("hour") || lower.starts_with("honor") || 
       lower.starts_with("honest") || lower.starts_with("heir") {
        return true;
    }
    
    // 'u' that sounds like "you" (consonant sound) - NOT vowel
    if lower.starts_with("university") || lower.starts_with("unicorn") ||
       lower.starts_with("union") || lower.starts_with("united") ||
       lower.starts_with("useful") || lower.starts_with("usual") {
        return false;
    }
    
    // 'eu' that sounds like "yoo" - consonant sound
    if lower.starts_with("europe") || lower.starts_with("euro") {
        return false;
    }
    
    // 'one' sounds like "wun" - consonant sound
    if lower.starts_with("one") {
        return false;
    }
    
    false
}

/// Levenshtein distance for spelling suggestions
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let len_a = a_chars.len();
    let len_b = b_chars.len();
    
    if len_a == 0 { return len_b; }
    if len_b == 0 { return len_a; }
    
    let mut matrix = vec![vec![0; len_b + 1]; len_a + 1];
    
    for i in 0..=len_a { matrix[i][0] = i; }
    for j in 0..=len_b { matrix[0][j] = j; }
    
    for i in 1..=len_a {
        for j in 1..=len_b {
            let cost = if a_chars[i-1] == b_chars[j-1] { 0 } else { 1 };
            matrix[i][j] = std::cmp::min(
                std::cmp::min(matrix[i-1][j] + 1, matrix[i][j-1] + 1),
                matrix[i-1][j-1] + cost
            );
        }
    }
    
    matrix[len_a][len_b]
}

// ============================================================================
// CONSOLE MODE
// ============================================================================

/// Simple console for interactive mode
pub struct Console {
    running: bool,
}

impl Console {
    pub fn new() -> Self {
        Self { running: false }
    }
    
    pub fn start(&mut self) {
        self.running = true;
        println!("🎮 Entering console mode. Type 'exit' to return.");
        
        while self.running {
            print!("{} ", "console>".purple().bold());
            let _ = std::io::stdout().flush();
            
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            
            if input == "exit" || input == ":exit" {
                self.running = false;
            } else if !input.is_empty() {
                println!("  Console received: {}", input);
            }
        }
    }
}