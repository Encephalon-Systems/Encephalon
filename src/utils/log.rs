// src/utils/log.rs - Validation result logging to Markdown files

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use chrono::Local;

/// Logger for validation results that writes to Markdown files
pub struct ValidationLogger {
    enabled: bool,
    log_dir: PathBuf,
    session_valid: usize,
    session_warning: usize,
    session_invalid: usize,
}

impl ValidationLogger {
    pub fn new() -> Self {
        Self {
            enabled: false,
            log_dir: PathBuf::from("logs"),
            session_valid: 0,
            session_warning: 0,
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

    /// Whether logging is currently turned on.
    pub fn is_enabled(&self) -> bool {
        self.enabled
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

    pub fn log_warning(&mut self, sentence: &str) {
        self.session_warning += 1;
        if self.enabled {
            self.write_log("WARNING", sentence, "⚠️");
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
        println!("   Warning: {} ⚠️", self.session_warning);
        println!("   Invalid: {} ❌", self.session_invalid);
        println!("   Total:   {}", self.session_valid + self.session_warning + self.session_invalid);
        if self.enabled {
            println!("   Logging: enabled -> {}", self.log_dir.display());
        } else {
            println!("   Logging: disabled");
        }
        println!();
    }
}
