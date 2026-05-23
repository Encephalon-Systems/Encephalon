// utils/colors.rs - Colored symbols and formatting for UI
use colored::*;
use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

/// Green checkmark inside brackets (bold)
pub fn check() -> String {
    format!("[{}]", "✓".green().bold())
}

/// Red X mark inside brackets (bold)
pub fn cross() -> String {
    format!("[{}]", "✗".red().bold())
}

/// Yellow warning symbol inside brackets (bold)
pub fn warn() -> String {
    format!("[{}]", "⚠".yellow().bold())
}

/// Blue info symbol inside brackets (bold)
pub fn info() -> String {
    format!("[{}]", "i".blue().bold())
}

/// Green checkmark for valid status (bold)
pub fn status_valid() -> String {
    format!("  {} VALID", "✓".green().bold())
}

/// Yellow warning for warn status (bold)
pub fn status_warn() -> String {
    format!("  {} WARN", "⚠".yellow().bold())
}

/// Red error for invalid status (bold)
pub fn status_error() -> String {
    format!("  {} ERROR", "✗".red().bold())
}

/// Blink yellow text three times (bold)
pub fn blink_yellow_three_times(text: &str) {
    let colored_text = text.yellow().bold().to_string();
    
    for i in 0..3 {
        print!("\r{}", colored_text);
        io::stdout().flush().unwrap();
        
        if i < 2 {
            sleep(Duration::from_millis(300));
            print!("\r{}\r", " ".repeat(text.len()));
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(300));
        }
    }
    println!();
}

/// Blink red text three times (bold)
pub fn blink_red_three_times(text: &str) {
    let colored_text = text.red().bold().to_string();
    
    for i in 0..3 {
        print!("\r{}", colored_text);
        io::stdout().flush().unwrap();
        
        if i < 2 {
            sleep(Duration::from_millis(300));
            print!("\r{}\r", " ".repeat(text.len()));
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(300));
        }
    }
    println!();
}

/// Blink yellow with custom pattern (bold)
pub fn blink_yellow_custom(text: &str, on_ms: u64, off_ms: u64, times: usize) {
    let colored_text = text.yellow().bold().to_string();
    
    for i in 0..times {
        print!("\r{}", colored_text);
        io::stdout().flush().unwrap();
        
        if i < times - 1 {
            sleep(Duration::from_millis(on_ms));
            print!("\r{}\r", " ".repeat(text.len()));
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(off_ms));
        }
    }
    println!();
}

/// Blink red with custom pattern (bold)
pub fn blink_red_custom(text: &str, on_ms: u64, off_ms: u64, times: usize) {
    let colored_text = text.red().bold().to_string();
    
    for i in 0..times {
        print!("\r{}", colored_text);
        io::stdout().flush().unwrap();
        
        if i < times - 1 {
            sleep(Duration::from_millis(on_ms));
            print!("\r{}\r", " ".repeat(text.len()));
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(off_ms));
        }
    }
    println!();
}

/// Generic blink function for any color (bold by default)
pub fn blink_text(text: &str, color: colored::Color, times: usize) {
    let colored_text = text.color(color).bold().to_string();
    
    for i in 0..times {
        print!("\r{}", colored_text);
        io::stdout().flush().unwrap();
        
        if i < times - 1 {
            sleep(Duration::from_millis(300));
            print!("\r{}\r", " ".repeat(text.len()));
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(300));
        }
    }
    println!();
}

/// Generic blink with custom timing (bold)
pub fn blink_text_custom(text: &str, color: colored::Color, on_ms: u64, off_ms: u64, times: usize) {
    let colored_text = text.color(color).bold().to_string();
    
    for i in 0..times {
        print!("\r{}", colored_text);
        io::stdout().flush().unwrap();
        
        if i < times - 1 {
            sleep(Duration::from_millis(on_ms));
            print!("\r{}\r", " ".repeat(text.len()));
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(off_ms));
        }
    }
    println!();
}

/// Wrapper that returns a blinking string with ANSI escape codes (bold)
pub fn blink_str(text: &str, color_code: &str) -> String {
    format!("\x1b[1;5;{}m{}\x1b[0m", color_code, text)  // 1 = bold, 5 = blink
}

// Convenience wrappers
pub fn blink_red_str(text: &str) -> String {
    blink_str(text, "31")  // 31 = red
}

pub fn blink_yellow_str(text: &str) -> String {
    blink_str(text, "33")  // 33 = yellow
}

pub fn blink_green_str(text: &str) -> String {
    blink_str(text, "32")  // 32 = green
}

pub fn blink_blue_str(text: &str) -> String {
    blink_str(text, "34")  // 34 = blue
}

/// Aliases for common use
pub fn ok() -> String { check() }
pub fn fail() -> String { cross() }
pub fn caution() -> String { warn() }