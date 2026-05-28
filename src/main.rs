// main.rs - Grammar Validation Shell with Enhanced Features & Full Color

mod lexicon;
mod patterns;
mod utils;

use std::io::{self, Write};
use std::time::Instant;
use std::fs::OpenOptions;
use std::io::Write as IoWrite;
use lexicon::{Lexicon, WordType, PatternPurpose};
use patterns::init_patterns;
use utils::{split_words, downcase_atom, ValidationLogger, Console};

use colored::*;
use messagio::{
    load_config, apply_config, enable_sound, disable_sound, 
    get_pulse_speed_ms, set_pulse_speed_ms, get_spinner_speed_ms,
    set_spinner_speed_ms, get_beep_interval_ms,
    pulse_custom, message, spinner, SOUND_ENABLED, SoundType, Color
};
use std::thread::sleep;
use std::time::Duration;
use rustyline::DefaultEditor;

// Global session statistics
struct SessionStats {
    total_validations: usize,
    valid_count: usize,
    warning_count: usize,
    error_count: usize,
    total_time_ms: u128,
}

impl SessionStats {
    fn new() -> Self {
        Self {
            total_validations: 0,
            valid_count: 0,
            warning_count: 0,
            error_count: 0,
            total_time_ms: 0,
        }
    }
    
    fn record(&mut self, result: ValidationResult, duration_ms: u128) {
        self.total_validations += 1;
        self.total_time_ms += duration_ms;
        match result {
            ValidationResult::Valid => self.valid_count += 1,
            ValidationResult::Warning => self.warning_count += 1,
            ValidationResult::Error => self.error_count += 1,
        }
    }
    
    fn display(&self) {
        println!();
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!("{}", "                    SESSION STATS".cyan().bold());
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!("  {} Total validations: {}", "📊".cyan(), self.total_validations);
        println!("  {} Valid: {} ({:.1}%)", 
            "✓".green(),
            self.valid_count,
            if self.total_validations > 0 { 
                (self.valid_count as f64 / self.total_validations as f64) * 100.0 
            } else { 0.0 });
        println!("  {} Warnings: {} ({:.1}%)",
            "⚠".yellow(),
            self.warning_count,
            if self.total_validations > 0 { 
                (self.warning_count as f64 / self.total_validations as f64) * 100.0 
            } else { 0.0 });
        println!("  {} Errors: {} ({:.1}%)",
            "✗".red(),
            self.error_count,
            if self.total_validations > 0 { 
                (self.error_count as f64 / self.total_validations as f64) * 100.0 
            } else { 0.0 });
        println!("  {} Average time: {:.2}ms", 
            "⏱️".cyan(),
            if self.total_validations > 0 {
                self.total_time_ms as f64 / self.total_validations as f64
            } else { 0.0 });
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!();
    }
    
    fn reset(&mut self) {
        self.total_validations = 0;
        self.valid_count = 0;
        self.warning_count = 0;
        self.error_count = 0;
        self.total_time_ms = 0;
    }
}

#[derive(Debug)]
enum ValidationResult {
    Valid,
    Warning,
    Error,
}

// Global settings
struct Settings {
    verbose: bool,
    auto_export: bool,
    export_filename: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            verbose: false,
            auto_export: false,
            export_filename: "grammar_results.txt".to_string(),
        }
    }
}

fn main() {
    // Initialize messagio with config
    let config = load_config();
    apply_config(&config);

    // Welcome message with enhanced styling
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║            GRAMMAR VALIDATION SHELL v2.0                 ║".cyan().bold());
    println!("{}", "║  Type a sentence. Get instant grammar feedback.          ║".cyan());
    println!("{}", "║  :quit to exit  •  :help for commands                    ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();

    // Show audio status
    if *SOUND_ENABLED.lock().unwrap() {
        pulse_custom("🎧 Audio feedback enabled - single beep mode!", Color::Green, SoundType::Beep, 1);
    } else {
        message("🔇 Audio disabled - type :help to see commands").color(Color::Yellow).send();
    }
    println!();

    let mut lexicon = Lexicon::new();

    // Show loading progress with spinner
    let spinner_handle = spinner("Loading lexicon and patterns");
    lexicon.load_all();
    init_patterns(&mut lexicon);
    spinner_handle.finish_success("Ready!");
    println!();

    // Show lexicon statistics
    show_lexicon_stats(&lexicon);
    println!();

    run(&lexicon);
}

fn show_lexicon_stats(lexicon: &Lexicon) {
    println!("{}", "════════════════════════════════════════════════════════".cyan().dimmed());
    println!("{}", "                    LEXICON STATS".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan().dimmed());
    
    let verb_count = lexicon.list_words_by_type(&WordType::VerbPl).len() +
                     lexicon.list_words_by_type(&WordType::VerbSg).len() +
                     lexicon.list_words_by_type(&WordType::VerbPast).len() +
                     lexicon.list_words_by_type(&WordType::VerbIng).len() +
                     lexicon.list_words_by_type(&WordType::VerbBe).len();
    
    let noun_count = lexicon.list_words_by_type(&WordType::NounSg).len() +
                     lexicon.list_words_by_type(&WordType::NounPl).len();
    
    let adj_count = lexicon.list_words_by_type(&WordType::Adjective).len();
    let adv_count = lexicon.list_words_by_type(&WordType::Adverb).len();
    let prep_count = lexicon.list_words_by_type(&WordType::Preposition).len();
    let conj_count = lexicon.list_words_by_type(&WordType::Conjunction).len();
    let det_count = lexicon.list_words_by_type(&WordType::Determiner).len();
    let pronoun_count = lexicon.list_words_by_type(&WordType::PronounSubj).len() +
                        lexicon.list_words_by_type(&WordType::PronounObj).len() +
                        lexicon.list_words_by_type(&WordType::PronounSg3).len();
    let aux_count = lexicon.list_words_by_type(&WordType::Auxiliary).len();
    let qword_count = lexicon.list_words_by_type(&WordType::QuestionWord).len();
    let num_count = lexicon.list_words_by_type(&WordType::Number).len();
    let ord_count = lexicon.list_words_by_type(&WordType::Ordinal).len();
    
    println!("  {} Total unique words: {}", "📚".cyan(), lexicon.word_count());
    println!("  {}", "─────────────────────────────────────────────".dimmed());
    println!("  {} Verbs:     {:>4} (Pl: {}, Sg: {}, Past: {}, Ing: {}, Be: {})", 
             "🔤".cyan(),
             verb_count,
             lexicon.list_words_by_type(&WordType::VerbPl).len(),
             lexicon.list_words_by_type(&WordType::VerbSg).len(),
             lexicon.list_words_by_type(&WordType::VerbPast).len(),
             lexicon.list_words_by_type(&WordType::VerbIng).len(),
             lexicon.list_words_by_type(&WordType::VerbBe).len());
    println!("  {} Nouns:     {:>4} (Sg: {}, Pl: {})", 
             "📚".cyan(),
             noun_count,
             lexicon.list_words_by_type(&WordType::NounSg).len(),
             lexicon.list_words_by_type(&WordType::NounPl).len());
    println!("  {} Adjectives: {:>4}", "🎨".cyan(), adj_count);
    println!("  {} Adverbs:   {:>4}", "⚡".cyan(), adv_count);
    println!("  {} Prepositions: {:>3}", "📍".cyan(), prep_count);
    println!("  {} Conjunctions: {:>3}", "🔗".cyan(), conj_count);
    println!("  {} Determiners: {:>3}", "🔍".cyan(), det_count);
    println!("  {} Pronouns:  {:>4} (Subj: {}, Obj: {}, Sg3: {})",
             "👤".cyan(),
             pronoun_count,
             lexicon.list_words_by_type(&WordType::PronounSubj).len(),
             lexicon.list_words_by_type(&WordType::PronounObj).len(),
             lexicon.list_words_by_type(&WordType::PronounSg3).len());
    println!("  {} Auxiliaries: {:>3}", "⚙️".cyan(), aux_count);
    println!("  {} Question words: {:>2}", "❓".cyan(), qword_count);
    println!("  {} Numbers:   {:>4} (Cardinal: {}, Ordinal: {})",
             "🔢".cyan(),
             num_count + ord_count,
             num_count, ord_count);
    println!("  {}", "─────────────────────────────────────────────".dimmed());
    println!("  {} Total patterns: {}", "📋".cyan(), lexicon.patterns.len());
    println!("  {} Sentence patterns: {}", "📝".cyan(), lexicon.get_sentence_patterns().len());
    println!("  {} Question patterns: {}", "❓".cyan(), lexicon.get_question_patterns().len());
    println!("  {} Negative patterns: {}", "🚫".cyan(), lexicon.get_negative_patterns().len());
    println!("  {} Echo patterns: {}", "🔊".cyan(), lexicon.get_echo_patterns().len());
    println!("{}", "════════════════════════════════════════════════════════".cyan().dimmed());
}

fn run(lexicon: &Lexicon) {
    let mut rl = DefaultEditor::new().unwrap();
    let mut stats = SessionStats::new();
    let mut settings = Settings::default();
    let mut logger = ValidationLogger::new();
    
    loop {
        let prompt = format!("{} ", "you >".green().bold());
        let readline = rl.readline(&prompt);
        match readline {
            Ok(input) => {
                let _ = rl.add_history_entry(input.as_str());
                let input = input.trim();
                
                if input.is_empty() { continue; }
                
                match input {
                    ":quit" | ":exit" => {
                        if stats.total_validations > 0 {
                            println!();
                            stats.display();
                        }
                        pulse_custom("  Goodbye!", Color::Green, SoundType::Beep, 2);
                        break;
                    }
                    ":help"     => print_help(),
                    ":stats"    => {
                        pulse_custom("📊 Showing lexicon statistics...", Color::Cyan, SoundType::Beep, 1);
                        show_lexicon_stats(lexicon);
                    }
                    ":list"     => {
                        pulse_custom("📚 Showing lexicon...", Color::Cyan, SoundType::Beep, 1);
                        lexicon.show_lexicon();
                    }
                    ":patterns" => {
                        pulse_custom("📋 Showing grammar patterns...", Color::Cyan, SoundType::Beep, 1);
                        lexicon.show_patterns_by_purpose();
                    }
                    ":audio"    => toggle_audio_menu(),
                    ":speed"    => show_speed_menu(),
                    ":session"  => stats.display(),
                    ":clear"    => {
                        lexicon.clear_cache();
                        pulse_custom("🧹 Cache cleared!", Color::Green, SoundType::Beep, 1);
                    }
                    ":reset"    => {
                        stats.reset();
                        pulse_custom("📊 Session statistics reset!", Color::Green, SoundType::Beep, 1);
                    }
                    ":verbose"  => {
                        settings.verbose = !settings.verbose;
                        let status = if settings.verbose { "enabled ✅" } else { "disabled 🔇" };
                        pulse_custom(&format!("Verbose mode {}", status), Color::Cyan, SoundType::Beep, 1);
                    }
                    ":export"   => {
                        settings.auto_export = !settings.auto_export;
                        let status = if settings.auto_export { "enabled ✅" } else { "disabled 🔇" };
                        pulse_custom(&format!("Auto-export {}", status), Color::Cyan, SoundType::Beep, 1);
                        if settings.auto_export {
                            message(&format!("Results will be saved to: {}", settings.export_filename)).color(Color::Cyan).send();
                        }
                    }
                    ":test"     => {
                        pulse_custom("🧪 Running validation tests...", Color::Cyan, SoundType::Beep, 1);
                        run_tests(lexicon);
                    }
                    ":log" => {
                        println!();
                        println!("{}", "════════════════════════════════════════════════════════".cyan());
                        println!("{}", "                     LOG COMMANDS".cyan().bold());
                        println!("{}", "════════════════════════════════════════════════════════".cyan());
                        println!();
                        println!("  {} :log on       — enable logging", "▶".green());
                        println!("  {} :log off      — disable logging", "▶".green());
                        println!("  {} :log summary  — show session stats", "▶".green());
                        println!("  {} :log dir      — set log directory", "▶".green());
                        println!();
                        println!("  📁 Log files use format: YYYY-DD-MM_month.md");
                        println!("     Example: 2024-15-01_January.md");
                        println!();
                        println!("{}", "════════════════════════════════════════════════════════".cyan());
                        println!();
                    }
                    ":log on" => {
                        logger.enable();
                    }
                    ":log off" => {
                        logger.disable();
                    }
                    ":log summary" => {
                        logger.show_summary();
                    }
                    cmd if cmd.starts_with(":log dir") => {
                        let parts: Vec<&str> = input.split_whitespace().collect();
                        if parts.len() < 3 {
                            message("Usage: :log dir <directory>").color(Color::Yellow).send();
                            message("Example: :log dir ./my_logs").color(Color::Cyan).send();
                        } else {
                            logger.set_directory(parts[2]);
                        }
                    }
                    cmd if cmd.starts_with(":batch") => {
                        let parts: Vec<&str> = input.split_whitespace().collect();
                        if parts.len() < 2 {
                            message("Usage: :batch <filename> - Validate sentences from a file")
                                .color(Color::Yellow)
                                .send();
                            message("Example: :batch tests.txt")
                                .color(Color::Cyan)
                                .send();
                        } else {
                            batch_validate(lexicon, parts[1], &mut stats, &settings, &mut logger);
                        }
                    }
                    cmd if cmd.starts_with(":suggest") => {
                        let parts: Vec<&str> = input.split_whitespace().collect();
                        if parts.len() < 2 {
                            message("Usage: :suggest <word> - Get spelling suggestions for a word")
                                .color(Color::Yellow)
                                .send();
                            message("Example: :suggest recieve")
                                .color(Color::Cyan)
                                .send();
                        } else {
                            let word = parts[1];
                            let suggestions = lexicon.suggest_corrections(word);
                            if suggestions.is_empty() {
                                pulse_custom(&format!("No suggestions for '{}'", word), Color::Yellow, SoundType::Warning, 2);
                            } else {
                                pulse_custom(&format!("Suggestions for '{}': {:?}", word, suggestions), Color::Cyan, SoundType::Beep, 1);
                            }
                        }
                    }
                    ":->console" => {
                        pulse_custom("🎮 Entering console mode...", Color::Cyan, SoundType::Beep, 1);
                        let mut console = Console::new();
                        console.start();
                        pulse_custom("🎮 Returned to grammar shell", Color::Cyan, SoundType::Beep, 1);
                    }
                    _           => {
                        let result = validate(lexicon, input, &settings, &mut logger);
                        let duration = result.1;
                        stats.record(result.0, duration);
                    }
                }
            }
            Err(_) => break,
        }
    }
}

fn batch_validate(lexicon: &Lexicon, filename: &str, stats: &mut SessionStats, settings: &Settings, logger: &mut ValidationLogger) {
    match std::fs::read_to_string(filename) {
        Ok(content) => {
            println!();
            pulse_custom(&format!("📄 Processing batch file: {}", filename), Color::Cyan, SoundType::Beep, 1);
            println!();
            
            let lines: Vec<&str> = content.lines()
                .filter(|l| !l.trim().is_empty())
                .collect();
            
            println!("  Found {} sentences to validate", lines.len());
            println!();
            
            for (i, line) in lines.iter().enumerate() {
                print!("  [{:>2}/{}] ", i + 1, lines.len());
                let result = validate(lexicon, line, settings, logger);
                stats.record(result.0, result.1);
                sleep(Duration::from_millis(300));
            }
            
            println!();
            pulse_custom("✅ Batch validation complete!", Color::Green, SoundType::Success, 2);
            stats.display();
        }
        Err(e) => {
            pulse_custom(&format!("Error reading file: {}", e), Color::Red, SoundType::Error, 2);
        }
    }
}

fn run_tests(lexicon: &Lexicon) {
    let test_sentences = vec![
        ("The cat sleeps.", true),
        ("The cats sleep.", true),
        ("She runs quickly.", true),
        ("She run quickly.", false),
        ("He is happy.", true),
        ("He are happy.", false),
        ("They are running.", true),
        ("They is running.", false),
        ("I am a doctor.", true),
        ("Me am a doctor.", false),
        ("Where is the station?", true),
        ("Where the station is?", false),
        ("I have two cats.", true),
        ("I have one cat.", true),
        ("I have one cats.", false),
        ("I have two cat.", false),
        ("She ate three apples.", true),
        ("He is first in line.", true),
        ("Give me half of the pizza.", true),
        // Fragment tests
        ("Hello", true),
        ("Hi", true),
        ("Yes", true),
        ("No", true),
        ("Why?", true),
        ("Where?", true),
        ("Who?", true),
    ];
    
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("{}", "                    TEST RESULTS".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
    
    let mut passed = 0;
    let mut failed = 0;
    
    // Create a temporary logger for tests (disabled)
    let mut temp_logger = ValidationLogger::new();
    
    for (sentence, expected_valid) in test_sentences {
        let result = validate(lexicon, sentence, &Settings::default(), &mut temp_logger);
        let is_valid = matches!(result.0, ValidationResult::Valid);
        let passed_test = is_valid == expected_valid;
        
        if passed_test {
            passed += 1;
            println!("  {} {} {}", "✓".green(), sentence, "✓".green());
        } else {
            failed += 1;
            println!("  {} {} {} (expected: {})", "✗".red(), sentence, "✗".red(), 
                if expected_valid { "valid" } else { "invalid" });
        }
    }
    
    println!();
    println!("  {} Passed: {} / {}", "✓".green(), passed, passed + failed);
    println!("  {} Failed: {} / {}", "✗".red(), failed, passed + failed);
    println!("  {} Success rate: {:.1}%", "📊".cyan(), (passed as f64 / (passed + failed) as f64) * 100.0);
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
}

fn validate(lexicon: &Lexicon, sentence: &str, settings: &Settings, logger: &mut ValidationLogger) -> (ValidationResult, u128) {
    let start = Instant::now();
    let lower = downcase_atom(sentence);
    let words = split_words(&lower);
    
    if words.is_empty() {
        return (ValidationResult::Error, 0);
    }

    // Tag every word using context-aware lookup
    let tagged: Vec<WordType> = words.iter().enumerate()
        .map(|(i, w)| {
            let prev = i.checked_sub(1).map(|j| words[j].as_str());
            let next = words.get(i + 1).map(|s| s.as_str());
            lexicon.get_type_with_context(w, prev, next)
        })
        .collect();

    // =====================================================
    // NUMBER AGREEMENT SEMANTIC CHECKING
    // =====================================================
    for i in 0..words.len() {
        if let WordType::Number = tagged[i] {
            if let Some(next_idx) = words.get(i + 1) {
                let next_tag = &tagged[i + 1];
                if matches!(next_tag, WordType::NounSg | WordType::NounPl) {
                    if !lexicon.check_number_agreement(&words[i], next_idx, next_tag) {
                        let error_msg = lexicon.get_number_agreement_error(&words[i], next_idx, next_tag);
                        pulse_error_enhanced(&format!("  ✗ {}", error_msg), 2);
                        println!();
                        return (ValidationResult::Error, start.elapsed().as_millis());
                    }
                }
            }
        }
    }

    // =====================================================
    // DETECT SENTENCE TYPE AND MATCH APPROPRIATE PATTERNS
    // =====================================================
    let trimmed = sentence.trim();
    let has_question_mark = trimmed.ends_with('?');
    let lower_trimmed = trimmed.to_lowercase();
    
    // Detect question by either question mark OR question word at start
    let is_question_word_start = lower_trimmed.starts_with("what ") ||
                                  lower_trimmed.starts_with("where ") ||
                                  lower_trimmed.starts_with("when ") ||
                                  lower_trimmed.starts_with("why ") ||
                                  lower_trimmed.starts_with("who ") ||
                                  lower_trimmed.starts_with("whom ") ||
                                  lower_trimmed.starts_with("whose ") ||
                                  lower_trimmed.starts_with("which ") ||
                                  lower_trimmed.starts_with("how ") ||
                                  lower_trimmed == "what" ||
                                  lower_trimmed == "where" ||
                                  lower_trimmed == "when" ||
                                  lower_trimmed == "why" ||
                                  lower_trimmed == "who" ||
                                  lower_trimmed == "how";
    
    let is_question = has_question_mark || is_question_word_start;
    let is_short_input = words.len() <= 2;
    let is_exclamation = trimmed.ends_with('!');
    let lower_sentence = sentence.to_lowercase();
    let is_negative = lower_sentence.contains(" not ") || 
                      lower_sentence.contains("n't") ||
                      lower_sentence.starts_with("not ") ||
                      lower_sentence.contains(" never ") ||
                      lower_sentence.contains(" no ");
    
    // Match patterns based on sentence type
    let pattern_matches = if is_question {
        // Try question patterns first
        let q_matches = lexicon.match_question_pattern(&words);
        if !q_matches.is_empty() {
            q_matches
        } else {
            // Fall back to echo patterns
            let echo_matches = lexicon.match_echo_pattern(&words);
            if !echo_matches.is_empty() {
                echo_matches
            } else if is_short_input {
                // For short inputs, try fragment patterns
                lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
            } else {
                lexicon.match_pattern(&words)
            }
        }
    } else if is_negative {
        let n_matches = lexicon.match_negative_pattern(&words);
        if !n_matches.is_empty() {
            n_matches
        } else if is_short_input {
            lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
        } else {
            lexicon.match_pattern(&words)
        }
    } else if is_exclamation {
        let matches = lexicon.match_pattern(&words);
        if !matches.is_empty() {
            matches
        } else if is_short_input {
            lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
        } else {
            vec![]
        }
    } else {
        let s_matches = lexicon.match_pattern(&words);
        if !s_matches.is_empty() {
            s_matches
        } else if is_short_input {
            // For short inputs like "Hello", "Yes", "No"
            let fragment_matches = lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment);
            if !fragment_matches.is_empty() {
                fragment_matches
            } else {
                lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment)
            }
        } else {
            vec![]
        }
    };
    
    let has_unknowns = tagged.iter().any(|t| *t == WordType::Unknown);
    let has_match = !pattern_matches.is_empty();
    
    let result_type = if !has_unknowns && has_match {
        ValidationResult::Valid
    } else if has_unknowns {
        ValidationResult::Warning
    } else {
        ValidationResult::Error
    };

    // Log the result
    match result_type {
        ValidationResult::Valid => {
            logger.log_valid(sentence);
        }
        ValidationResult::Error => {
            logger.log_invalid(sentence);
        }
        ValidationResult::Warning => {}
    }

    // Status line
    match result_type {
        ValidationResult::Valid => {
            pulse_custom(&format!("  {}", status_valid()), Color::Green, SoundType::Success, 2);
        }
        ValidationResult::Warning => {
            pulse_custom(&format!("  {} Unknown words detected", status_warn()), Color::Yellow, SoundType::Warning, 3);
        }
        ValidationResult::Error => {
            pulse_error_enhanced(&format!("  {}!!! No pattern match !!!", status_error()), 3);
        }
    }

    // Tagged word breakdown
    print!("     ");
    for (word, tag) in words.iter().zip(&tagged) {
        if *tag == WordType::Unknown {
            print!("{}  ", format!("{}[⚠?]", word).yellow().bold());
        } else if matches!(result_type, ValidationResult::Error) && !has_unknowns {
            print!("{}[{}]  ", format!("{}", word).red().bold(), abbrev(tag));
        } else {
            print!("{}[{}]  ", word.cyan(), abbrev(tag).dimmed());
        }
    }
    println!();

    // Pattern match feedback
    if has_match {
        message("✓ Pattern matched: ")
            .colored_text(&pattern_matches.join(", "), Color::Cyan)
            .with_sound(SoundType::Success)
            .send();
    } else {
        let diag = lexicon.diagnose(&words);

        if !diag.unknown.is_empty() {
            message("⚠ Unknown words detected: ")
                .colored_text(&diag.unknown.join(", "), Color::Yellow)
                .with_sound(SoundType::Warning)
                .send();
            
            for unknown in &diag.unknown {
                let suggestions = lexicon.suggest_corrections(unknown);
                if !suggestions.is_empty() {
                    message(&format!("  Did you mean: {}", suggestions.join(", ")))
                        .color(Color::Cyan)
                        .send();
                }
            }
        }

        if let Some(pat) = &diag.best_pattern {
            if let Some(fail) = &diag.best_fail {
                let error_msg = format!("✗ Closest pattern: {} — '{}' is {} but expected {}", 
                    pat, fail.word, abbrev(&fail.actual), abbrev(&fail.expected));
                
                pulse_error_enhanced(&error_msg, 2);
                
                message(&format!("  💡 Problem word: '{}'", fail.word))
                    .color(Color::Red)
                    .send();
                message(&format!("     {}", fail.friendly_message()))
                    .color(Color::Yellow)
                    .send();
            } else {
                let warn_msg = format!("⚠ Closest pattern: {} — structure mismatch", pat);
                pulse_warning_enhanced(&warn_msg, 2);
            }
        } else {
            pulse_error_enhanced("✗ No close pattern found — try :patterns to see available structures", 3);
        }
    }
    
    // Verbose output if enabled
    if settings.verbose {
        println!();
        println!("  {} Verbose Analysis:", "🔍".dimmed());
        println!("     Words: {:?}", words);
        println!("     Tags: {:?}", tagged.iter().map(abbrev).collect::<Vec<_>>());
        println!("     Pattern matches: {}", pattern_matches.len());
        if !pattern_matches.is_empty() {
            println!("     Matched: {:?}", pattern_matches);
        }
        println!("     Is question: {}", is_question);
        println!("     Is negative: {}", is_negative);
        println!("     Is short input: {}", is_short_input);
    }
    
    // Auto-export if enabled
    if settings.auto_export {
        export_result(sentence, &result_type, &settings.export_filename);
    }
    
    // Calculate complexity score
    let complexity = calculate_complexity(&words, &tagged);
    if complexity > 5.0 {
        println!("  {} Sentence complexity: {:.1}/10 {}", "📊".cyan(), complexity, "(complex)".red());
    } else if complexity > 2.0 {
        println!("  {} Sentence complexity: {:.1}/10 {}", "📊".cyan(), complexity, "(moderate)".yellow());
    } else {
        println!("  {} Sentence complexity: {:.1}/10 {}", "📊".cyan(), complexity, "(simple)".green());
    }
    
    println!();
    
    let duration = start.elapsed();
    (result_type, duration.as_millis())
}

fn export_result(sentence: &str, result: &ValidationResult, filename: &str) {
    let result_str = match result {
        ValidationResult::Valid => "VALID ✅",
        ValidationResult::Warning => "WARNING ⚠",
        ValidationResult::Error => "ERROR ✗",
    };
    
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(filename) 
    {
        let _ = writeln!(file, "{}: {}", result_str, sentence);
    }
}

fn calculate_complexity(words: &[String], tagged: &[WordType]) -> f64 {
    let word_count = words.len() as f64;
    let unique_types = tagged.iter()
        .filter(|t| !matches!(t, WordType::Unknown))
        .collect::<std::collections::HashSet<_>>()
        .len() as f64;
    
    let avg_length: f64 = words.iter()
        .map(|w| w.len() as f64)
        .sum::<f64>() / word_count.max(1.0);
    
    let complexity = (word_count * 0.3) + (unique_types * 0.5) + (avg_length * 0.2);
    complexity.min(10.0).max(0.0)
}

// ============================================================================
// ENHANCED PULSING FUNCTIONS
// ============================================================================

fn pulse_error_enhanced(text: &str, times: usize) {
    let pulse_speed = 150;
    
    for i in 0..times {
        print!("\r");
        for _ in 0..text.len() + 5 {
            print!(" ");
        }
        print!("\r");
        
        print!("\r{}", text.color(Color::BrightRed).bold().to_string());
        io::stdout().flush().unwrap();
        
        let _ = play_error_sound();
        
        if i < times - 1 {
            sleep(Duration::from_millis(pulse_speed));
            print!("\r{}", text.color(Color::Red).dimmed().to_string());
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(pulse_speed));
        }
    }
    println!();
}

fn pulse_warning_enhanced(text: &str, times: usize) {
    let pulse_speed = 150;
    
    for i in 0..times {
        print!("\r{}", text.color(Color::BrightYellow).bold().to_string());
        io::stdout().flush().unwrap();
        let _ = play_warning_sound();
        
        if i < times - 1 {
            sleep(Duration::from_millis(pulse_speed));
            print!("\r{}", text.color(Color::Yellow).dimmed().to_string());
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(pulse_speed));
        }
    }
    println!();
}

fn play_error_sound() -> Result<(), String> {
    if !*SOUND_ENABLED.lock().unwrap() {
        return Ok(());
    }
    messagio::play_error_sound()
}

fn play_warning_sound() -> Result<(), String> {
    if !*SOUND_ENABLED.lock().unwrap() {
        return Ok(());
    }
    messagio::play_warning_sound()
}

fn abbrev(t: &WordType) -> &'static str {
    match t {
        WordType::Determiner  => "Det",
        WordType::QuestionWord => "Q",
        WordType::NounSg      => "N.sg",
        WordType::NounPl      => "N.pl",
        WordType::VerbSg      => "V.sg",
        WordType::VerbPl      => "V.pl",
        WordType::VerbBase    => "V.base",
        WordType::VerbPast    => "V.past",
        WordType::VerbIng     => "V.ing",
        WordType::VerbBe      => "V.be",
        WordType::PronounSubj => "Pro.subj",
        WordType::PronounObj  => "Pro.obj",
        WordType::PronounSg3  => "Pro.3sg",
        WordType::Auxiliary   => "Aux",
        WordType::Adjective   => "Adj",
        WordType::Preposition => "Prep",
        WordType::Adverb      => "Adv",
        WordType::Conjunction => "Conj",
        WordType::Apostrophe  => "'",
        WordType::Number      => "Num",
        WordType::Ordinal     => "Ord",
        WordType::Interjection => "Intj",
        WordType::Unknown     => "?",
    }
}

fn status_valid() -> String {
    format!("✓ VALID")
}

fn status_warn() -> String {
    format!("⚠ WARN")
}

fn status_error() -> String {
    format!("✗ ERROR")
}

fn print_help() {
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("{}", "                     COMMAND HELP".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
    message("").colored_text("Type any sentence to validate it.", Color::White).send();
    println!();
    message("Status indicators (one beep per pulse):").send();
    pulse_custom(&format!("  {}", status_valid()), Color::Green, SoundType::Success, 1);
    pulse_custom(&format!("  {}", status_warn()), Color::Yellow, SoundType::Warning, 1);
    pulse_error_enhanced(&format!("  {}", status_error()), 1);
    println!();
    message("Commands:").send();
    println!("  {} :list      — show all words in lexicon", "▶".green());
    println!("  {} :stats     — show lexicon statistics", "▶".green());
    println!("  {} :patterns  — show all grammar patterns", "▶".green());
    println!("  {} :audio     — toggle audio feedback", "▶".green());
    println!("  {} :speed     — show/adjust animation speeds", "▶".green());
    println!("  {} :session   — show session statistics", "▶".green());
    println!("  {} :clear     — clear word type cache", "▶".green());
    println!("  {} :reset     — reset session statistics", "▶".green());
    println!("  {} :verbose   — toggle verbose output", "▶".green());
    println!("  {} :export    — toggle auto-export to file", "▶".green());
    println!("  {} :test      — run validation tests", "▶".green());
    println!("  {} :batch     — validate sentences from a file", "▶".green());
    println!("  {} :suggest   — show spelling suggestions", "▶".green());
    println!("  {} :log       — logging commands", "▶".green());
    println!("  {} :->console — enter console mode", "▶".green());
    println!("  {} :quit      — exit", "▶".green());
    println!();
    message("Logging Commands:").send();
    println!("  • {} :log on       — enable logging to logs/YYYY-DD-MM_month.md", "▶".green());
    println!("  • {} :log off      — disable logging", "▶".green());
    println!("  • {} :log summary  — show current session stats", "▶".green());
    println!("  • {} :log dir      — change log directory (default: logs/)", "▶".green());
    println!();
    message("Audio & Visual Feedback:").send();
    println!("  • Valid sentences: {} + {}", "Green pulse".green(), "single beep".green());
    println!("  • Warnings: {} + {}", "Yellow pulse".yellow(), "single warning beep".yellow());
    println!("  • Errors: {} + {}", "BRIGHT RED dramatic pulse".bright_red(), "single error beep".red());
    println!("  • Unknown words: {} with ⚠ symbol", "Warning style".yellow());
    println!("  • ONE beep per pulse - perfectly synchronized!");
    println!("  • Error pulses are extra dramatic with clearing and bright colors!");
    println!();
    message("Session Features:").send();
    println!("  • Track validation statistics with {}", ":session".yellow());
    println!("  • Reset stats with {}", ":reset".yellow());
    println!("  • Enable verbose mode with {} for detailed analysis", ":verbose".yellow());
    println!("  • Auto-export results with {}", ":export".yellow());
    println!("  • Run test suite with {}", ":test".yellow());
    println!("  • Batch process files with {} <filename>", ":batch".yellow());
    println!("  • Log results to Markdown files with {}", ":log".yellow());
    println!("  • Enter console mode with {}", ":->console".yellow());
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
}

fn toggle_audio_menu() {
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("{}", "                     AUDIO SETTINGS".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();

    let is_enabled = *SOUND_ENABLED.lock().unwrap();
    let config = load_config();
    println!("  Audio is currently: {}", if is_enabled { "🔊 ON".green() } else { "🔇 OFF".red() });
    println!("  Volume: {}%", config.volume_percent);
    println!("  Pulse speed: {}ms", get_pulse_speed_ms());
    println!();
    println!("  Beep mode: {}", "SINGLE BEEP PER PULSE".green().bold());
    println!();

    println!("  Commands:");
    println!("    • {} - Toggle audio on/off", "A".yellow());
    println!("    • {} - Volume up", "+".yellow());
    println!("    • {} - Volume down", "-".yellow());
    println!("    • {} - Set pulse speed", "S".yellow());
    println!("    • {} - Test sounds", "T".yellow());
    println!("    • {} - Back to main", "B".yellow());
    println!();

    loop {
        print!("{} ", "audio>".purple().bold());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim().to_lowercase();

        match input.as_str() {
            "a" => {
                if *SOUND_ENABLED.lock().unwrap() {
                    disable_sound();
                    pulse_custom("🔇 Audio disabled", Color::Yellow, SoundType::Warning, 2);
                } else {
                    enable_sound();
                    pulse_custom("🔊 Audio enabled", Color::Green, SoundType::Success, 2);
                }
            }
            "+" => {
                let mut config = load_config();
                let new_vol = (config.volume_percent + 5).min(100);
                config.volume_percent = new_vol;
                apply_config(&config);
                pulse_custom(&format!("Volume: {}%", new_vol), Color::Cyan, SoundType::Beep, 1);
            }
            "-" => {
                let mut config = load_config();
                let new_vol = (config.volume_percent as i32 - 5).max(0) as u32;
                config.volume_percent = new_vol;
                apply_config(&config);
                pulse_custom(&format!("Volume: {}%", new_vol), Color::Cyan, SoundType::Beep, 1);
            }
            "s" => {
                print!("  Enter pulse speed (ms, 50-1000): ");
                io::stdout().flush().unwrap();
                let mut speed_input = String::new();
                io::stdin().read_line(&mut speed_input).unwrap();
                if let Ok(speed) = speed_input.trim().parse::<u64>() {
                    let speed = speed.clamp(50, 1000);
                    set_pulse_speed_ms(speed);
                    pulse_custom(&format!("Pulse speed set to {}ms", speed), Color::Green, SoundType::Beep, 1);
                } else {
                    pulse_error_enhanced("Invalid speed value", 2);
                }
            }
            "t" => {
                pulse_custom("Testing sounds...", Color::Cyan, SoundType::Beep, 1);
                sleep(Duration::from_millis(300));
                pulse_custom("✓ Success beep", Color::Green, SoundType::Success, 1);
                sleep(Duration::from_millis(300));
                pulse_custom("⚠ Warning beep", Color::Yellow, SoundType::Warning, 1);
                sleep(Duration::from_millis(300));
                pulse_error_enhanced("✗ Error beep", 1);
            }
            "b" | "back" => {
                pulse_custom("Returning to main shell", Color::Cyan, SoundType::Beep, 1);
                break;
            }
            _ => {
                pulse_custom("Unknown command. Use A, +, -, S, T, or B", Color::Yellow, SoundType::Warning, 2);
            }
        }
    }
    println!();
}

fn show_speed_menu() {
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("{}", "                     SPEED SETTINGS".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();

    println!("  Current settings:");
    println!("    • Pulse speed: {}ms (between state changes)", get_pulse_speed_ms());
    println!("    • Spinner speed: {}ms (per frame)", get_spinner_speed_ms());
    println!("    • Beep interval: {}ms (between multiple beeps)", get_beep_interval_ms());
    println!();

    println!("  Presets:");
    println!("    • {} - Slow (500ms)", "1".yellow());
    println!("    • {} - Normal (300ms)", "2".yellow());
    println!("    • {} - Fast (150ms)", "3".yellow());
    println!("    • {} - Very Fast (75ms)", "4".yellow());
    println!("    • {} - Custom", "5".yellow());
    println!("    • {} - Back to main", "B".yellow());
    println!();

    loop {
        print!("{} ", "speed>".purple().bold());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim().to_lowercase();

        match input.as_str() {
            "1" => {
                set_pulse_speed_ms(500);
                set_spinner_speed_ms(150);
                pulse_custom("Speed set to: SLOW", Color::Cyan, SoundType::Beep, 1);
            }
            "2" => {
                set_pulse_speed_ms(300);
                set_spinner_speed_ms(100);
                pulse_custom("Speed set to: NORMAL", Color::Cyan, SoundType::Beep, 1);
            }
            "3" => {
                set_pulse_speed_ms(150);
                set_spinner_speed_ms(60);
                pulse_custom("Speed set to: FAST", Color::Cyan, SoundType::Beep, 1);
            }
            "4" => {
                set_pulse_speed_ms(75);
                set_spinner_speed_ms(30);
                pulse_custom("Speed set to: VERY FAST", Color::Cyan, SoundType::Beep, 1);
            }
            "5" => {
                print!("  Enter custom pulse speed (ms, 50-1000): ");
                io::stdout().flush().unwrap();
                let mut speed_input = String::new();
                io::stdin().read_line(&mut speed_input).unwrap();
                if let Ok(speed) = speed_input.trim().parse::<u64>() {
                    let speed = speed.clamp(50, 1000);
                    set_pulse_speed_ms(speed);
                    pulse_custom(&format!("Pulse speed set to {}ms", speed), Color::Green, SoundType::Beep, 1);
                } else {
                    pulse_error_enhanced("Invalid speed value", 2);
                }
            }
            "b" | "back" => {
                pulse_custom("Returning to main shell", Color::Cyan, SoundType::Beep, 1);
                break;
            }
            _ => {
                pulse_custom("Unknown command. Use 1-5 or B", Color::Yellow, SoundType::Warning, 2);
            }
        }
    }
    println!();
}