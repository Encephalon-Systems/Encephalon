// src/utils/mod.rs - Utility functions for the grammar system

use colored::Colorize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use chrono::Local;

/// Split a sentence into words (handles punctuation)
pub fn split_words(sentence: &str) -> Vec<String> {
    sentence
        .split_whitespace()
        .map(|word| {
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
// LOGGING SYSTEM
// ============================================================================

/// Logger for validation results that writes to Markdown files
pub struct ValidationLogger {
    enabled: bool,
    log_dir: PathBuf,
    session_valid: usize,
    session_invalid: usize,
}

impl ValidationLogger {
    pub fn new() -> Self {
        Self {
            enabled: false,
            log_dir: PathBuf::from("logs"),
            session_valid: 0,
            session_invalid: 0,
        }
    }
    
    pub fn enable(&mut self) {
        self.enabled = true;
        let _ = fs::create_dir_all(&self.log_dir);
        println!("✓ Logging enabled -> {}", self.log_dir.display());
    }
    
    pub fn disable(&mut self) {
        self.enabled = false;
        println!("🔇 Logging disabled");
    }
    
    pub fn set_directory(&mut self, dir: &str) {
        self.log_dir = PathBuf::from(dir);
        let _ = fs::create_dir_all(&self.log_dir);
        println!("📁 Log directory set to: {}", self.log_dir.display());
    }
    
    pub fn log_valid(&mut self, sentence: &str) {
        self.session_valid += 1;
        if self.enabled {
            self.write_log("VALID", sentence, "✅");
        }
    }
    
    pub fn log_invalid(&mut self, sentence: &str) {
        self.session_invalid += 1;
        if self.enabled {
            self.write_log("INVALID", sentence, "❌");
        }
    }
    
    fn write_log(&self, status: &str, sentence: &str, emoji: &str) {
        let date = Local::now();
        let filename = format!("{}.md", date.format("%Y-%d-%m_%B"));
        let filepath = self.log_dir.join(filename);
        
        let log_entry = format!(
            "| {} | {} | {} | {} |\n",
            date.format("%H:%M:%S"),
            emoji,
            status,
            sentence
        );
        
        let file_exists = filepath.exists();
        
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&filepath)
        {
            if !file_exists {
                let _ = writeln!(file, "# Grammar Validation Log\n");
                let _ = writeln!(file, "| Time | Status | Result | Sentence |");
                let _ = writeln!(file, "|------|--------|--------|----------|");
            }
            let _ = write!(file, "{}", log_entry);
        }
    }
    
    pub fn show_summary(&self) {
        println!();
        println!("📊 Session Summary:");
        println!("   Valid:   {} ✅", self.session_valid);
        println!("   Invalid: {} ❌", self.session_invalid);
        println!("   Total:   {}", self.session_valid + self.session_invalid);
        if self.enabled {
            println!("   Logging: enabled -> {}", self.log_dir.display());
        } else {
            println!("   Logging: disabled");
        }
        println!();
    }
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