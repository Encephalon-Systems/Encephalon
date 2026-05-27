// utils/log.rs - Simple validation logger with Markdown formatting

use colored::*;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use chrono::Local;

pub struct ValidationLogger {
    log_dir: PathBuf,
    enabled: bool,
    session_start: String,
    valid_count: usize,
    invalid_count: usize,
    entries: Vec<String>,
}

impl ValidationLogger {
    /// Create a new logger with default settings
    pub fn new() -> Self {
        let now = Local::now();
        let log_dir = PathBuf::from("logs");
        
        // Create logs directory if it doesn't exist
        if !log_dir.exists() {
            let _ = std::fs::create_dir_all(&log_dir);
        }
        
        ValidationLogger {
            log_dir,
            enabled: false,
            session_start: now.format("%Y-%m-%d %H:%M:%S").to_string(),
            valid_count: 0,
            invalid_count: 0,
            entries: Vec::new(),
        }
    }
    
    /// Get the current log file path based on date
    /// Format: YYYY-DD-MM_month.md (e.g., 2024-15-01_January.md)
    fn get_log_path(&self) -> PathBuf {
        let now = Local::now();
        let year = now.format("%Y").to_string();
        let day = now.format("%d").to_string();
        let month_num = now.format("%m").to_string();
        let month_name = now.format("%B").to_string();
        let filename = format!("{}-{}-{}_{}.md", year, day, month_num, month_name);
        self.log_dir.join(filename)
    }
    
    /// Enable logging
    pub fn enable(&mut self) {
        self.enabled = true;
        let log_path = self.get_log_path();
        println!("{}", format!("📝 Logging enabled → {}", log_path.display()).green());
    }
    
    /// Disable logging
    pub fn disable(&mut self) {
        if self.enabled {
            self.flush_session();
        }
        self.enabled = false;
        println!("{}", "🔇 Logging disabled".yellow());
    }
    
    /// Set log directory path
    pub fn set_directory(&mut self, path: &str) {
        self.log_dir = PathBuf::from(path);
        if !self.log_dir.exists() {
            let _ = std::fs::create_dir_all(&self.log_dir);
        }
        if self.enabled {
            println!("{}", format!("📝 Log directory changed to {}", self.log_dir.display()).green());
        }
    }
    
    /// Log a valid sentence
    pub fn log_valid(&mut self, sentence: &str) {
        if !self.enabled {
            return;
        }
        
        let timestamp = Local::now().format("%H:%M:%S").to_string();
        let entry = format!("- [{}] **VALID:** {}", timestamp, sentence);
        
        self.entries.push(entry);
        self.valid_count += 1;
        println!("{}", "   [Logged: VALID ✓]".dimmed());
    }
    
    /// Log an invalid sentence
    pub fn log_invalid(&mut self, sentence: &str) {
        if !self.enabled {
            return;
        }
        
        let timestamp = Local::now().format("%H:%M:%S").to_string();
        let entry = format!("- [{}] **INVALID:** {}", timestamp, sentence);
        
        self.entries.push(entry);
        self.invalid_count += 1;
        println!("{}", "   [Logged: INVALID ✗]".dimmed());
    }
    
    /// Show session statistics
    pub fn show_summary(&self) {
        if !self.enabled {
            println!("{}", "⚠ Logging is disabled. Use :log on to enable".yellow());
            return;
        }
        
        println!();
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!("{}", "                    LOGGER STATS".cyan().bold());
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!("  📁 Log directory: {}", self.log_dir.display());
        println!("  📄 Current log: {}", self.get_log_path().display());
        println!("  🕐 Session started: {}", self.session_start);
        println!("  ✅ Valid: {}", self.valid_count);
        println!("  ❌ Invalid: {}", self.invalid_count);
        println!("  📊 Total: {}", self.valid_count + self.invalid_count);
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!();
    }
    
    /// Write the session to the log file
    fn flush_session(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        
        let now = Local::now();
        let session_end = now.format("%Y-%m-%d %H:%M:%S").to_string();
        let total = self.valid_count + self.invalid_count;
        let log_path = self.get_log_path();
        
        let mut content = String::new();
        
        // Check if file exists and has header
        let file_exists = log_path.exists();
        
        if !file_exists {
            // Write header for new file
            content.push_str(&format!(
                "# Grammar Validation Log\n\n\
                **Created:** {}\n\n\
                ---\n\n",
                self.session_start
            ));
        } else {
            content.push_str("\n---\n\n");
        }
        
        // Write session
        content.push_str(&format!(
            "## Session {}\n\n",
            now.format("%Y-%m-%d %H:%M:%S")
        ));
        
        for entry in &self.entries {
            content.push_str(&format!("{}\n", entry));
        }
        
        content.push_str(&format!(
            "\n**Summary:** {} total ({} valid, {} invalid)\n\
            **Ended:** {}\n\n",
            total, self.valid_count, self.invalid_count, session_end
        ));
        
        // Ensure directory exists
        if let Some(parent) = log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        
        // Append to file
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = file.write_all(content.as_bytes());
        }
        
        // Clear for next session
        self.entries.clear();
        self.valid_count = 0;
        self.invalid_count = 0;
        self.session_start = session_end;
    }
}

impl Drop for ValidationLogger {
    fn drop(&mut self) {
        if self.enabled && !self.entries.is_empty() {
            self.flush_session();
        }
    }
}