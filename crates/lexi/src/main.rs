// main.rs - Grammar Validation Shell with Enhanced Features & Full Color
//
// The `lexi` REPL. Before the workspace split this file declared its OWN copy of
// the engine's module tree (`mod lexicon; mod patterns; ...`), so the shipped
// binary was a second, separately-compiled build of the engine — one the test
// suite never covered, and one that could not see `concepts` at all, which is
// why a `crate::concepts` use inside lexicon/** used to break the binary while
// the library still built. It now consumes the engine as a normal dependency,
// and that whole failure mode is gone.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::time::Instant;

use lexicon_grammaticae::lexicon::{self, Lexicon, PatternPurpose, WordType};
use lexicon_grammaticae::patterns::{self, init_patterns};
use lexicon_grammaticae::utils::{
    self, downcase_atom, split_sentences, split_words, Console, ValidationLogger,
};
use lexicon_grammaticae::math;
use lexicon_grammaticae::validator::{self, ValidationResult};
#[cfg(feature = "markdown")]
use lexicon_grammaticae::markdown;

use lexi::validator_cli::{self, CliValidator};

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

fn is_audio_available() -> bool {
    rodio::OutputStream::try_default().is_ok()
}

fn main() {
    use std::io::IsTerminal;

    let mut config = load_config();
    if config.audio_enabled && (!std::io::stdout().is_terminal() || !is_audio_available()) {
        config.audio_enabled = false;
    }
    apply_config(&config);

    // Welcome message with enhanced styling
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    {
        // Box interior is 58 columns wide; center the versioned title.
        const INNER: usize = 58;
        let title = format!("GRAMMAR VALIDATION SHELL v{}", env!("CARGO_PKG_VERSION"));
        let pad = INNER.saturating_sub(title.chars().count());
        let (left, right) = (pad / 2, pad - pad / 2);
        let line = format!("║{}{}{}║", " ".repeat(left), title, " ".repeat(right));
        println!("{}", line.cyan().bold());
    }
    println!("{}", "║  Type one or more sentences. Get instant feedback.       ║".cyan());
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

    math::load_math_patterns(&mut lexicon);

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
    println!("  {} Advanced (multi-clause): {}", "🧩".cyan(), lexicon.get_advanced_patterns().len());
    println!("{}", "════════════════════════════════════════════════════════".cyan().dimmed());
}

fn run(lexicon: &Lexicon) {
    let mut rl = DefaultEditor::new().unwrap();
    let mut stats = SessionStats::new();
    let mut settings = Settings::default();
    let mut logger = ValidationLogger::new();
    let validator = CliValidator::new(lexicon);
    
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
                    ":advanced" => {
                        pulse_custom("🧩 Showing advanced multi-clause patterns...", Color::Cyan, SoundType::Beep, 1);
                        let adv = lexicon.get_advanced_patterns();
                        println!("  {} advanced multi-clause pattern(s)", adv.len().to_string().cyan());
                        const SHOWN: usize = 40;
                        for p in adv.iter().take(SHOWN) {
                            let types: Vec<String> = p.types.iter().map(|t| format!("{:?}", t)).collect();
                            println!("    {} {}", p.name.green(), types.join(" ").dimmed());
                        }
                        if adv.len() > SHOWN {
                            println!("    {} … and {} more", "".dimmed(), adv.len() - SHOWN);
                        }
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
                    ":export-ml" => {
                        pulse_custom("🤖 Exporting ML training data...", Color::Cyan, SoundType::Beep, 1);
                        let ml_data = lexicon::multi_def_speech::export_for_ml();
                        
                        let filename = "ml_training_data.json";
                        match std::fs::write(filename, &ml_data) {
                            Ok(_) => {
                                pulse_custom(&format!("✅ ML training data exported to {}", filename), Color::Green, SoundType::Success, 2);
                                println!();
                                println!("  📊 Data includes:");
                                println!("     • {} multi-definition words", lexicon::multi_def_speech::MULTI_DEF_WORDS.len());
                                println!("     • Ambiguity scores for each word");
                                println!("     • Frequency ranks");
                                println!("     • Semantic field annotations");
                                println!("     • Register information");
                                println!();
                            }
                            Err(e) => {
                                pulse_custom(&format!("❌ Failed to export: {}", e), Color::Red, SoundType::Error, 2);
                            }
                        }
                    }
                    ":feature-vector" => {
                        let parts: Vec<&str> = input.split_whitespace().collect();
                        if parts.len() < 2 {
                            message("Usage: :feature-vector <word>").color(Color::Yellow).send();
                            message("Example: :feature-vector run").color(Color::Cyan).send();
                        } else {
                            let word = parts[1];
                            if lexicon::multi_def_speech::is_multi_def(word) {
                                let features = lexicon::multi_def_speech::get_feature_vector(word, None, None, lexicon);
                                pulse_custom(&format!("Feature vector for '{}': {:?}", word, features), Color::Cyan, SoundType::Beep, 1);
                                
                                if let Some(entry) = lexicon::multi_def_speech::get_enriched_entry(word) {
                                    println!();
                                    println!("  Enriched data:");
                                    println!("    • Ambiguity score: {:.2}", entry.ambiguity_score);
                                    println!("    • Frequency rank: {:?}", entry.frequency_rank);
                                    println!("    • Semantic field: {:?}", entry.semantic_field);
                                    println!("    • Register: {:?}", entry.register);
                                    println!("    • Possible types: {:?}", entry.types);
                                }
                            } else {
                                pulse_custom(&format!("'{}' is not a multi-definition word", word), Color::Yellow, SoundType::Warning, 2);
                            }
                        }
                    }
                    ":debug-what" => {
                        println!("\n🔍 Debugging 'what are you':");
                        let test_words = vec!["what".to_string(), "are".to_string(), "you".to_string()];
                        println!("  Words: {:?}", test_words);
                        
                        // Tag the words
                        let tagged: Vec<WordType> = test_words.iter()
                            .enumerate()
                            .map(|(i, w)| {
                                let prev = i.checked_sub(1).map(|j| test_words[j].as_str());
                                let next = test_words.get(i + 1).map(|s| s.as_str());
                                lexicon.get_type_with_context(w, prev, next)
                            })
                            .collect();
                        println!("  Tags: {:?}", tagged);
                        
                        // Check what patterns match
                        let all_matches = lexicon.match_any_pattern(&test_words);
                        println!("  All matching patterns: {:?}", all_matches);
                        
                        let q_matches = lexicon.match_question_pattern(&test_words);
                        println!("  Question patterns: {:?}", q_matches);
                        
                        let sentence_matches = lexicon.match_sentence_pattern(&test_words);
                        println!("  Sentence patterns: {:?}", sentence_matches);
                        
                        let fragment_matches = lexicon.match_pattern_by_purpose(&test_words, PatternPurpose::Fragment);
                        println!("  Fragment patterns: {:?}", fragment_matches);
                        
                        // Check specific patterns
                        let target_patterns = ["q_what_are_you", "q_what_are_pronoun", "q_what_are_pronoun_verb"];
                        for pat_name in target_patterns {
                            let matches = lexicon.does_pattern_match(&test_words, pat_name);
                            println!("  Pattern '{}' matches: {}", pat_name, matches);
                        }
                        
                        // Also check patterns that start with q_what
                        let what_patterns: Vec<&String> = lexicon.patterns.iter()
                            .filter(|p| p.name.starts_with("q_what") && p.name.contains("are"))
                            .map(|p| &p.name)
                            .collect();
                        println!("  Available 'what are' patterns: {:?}", what_patterns);
                        println!();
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
                            batch_validate(&validator, parts[1], &mut stats, &settings, &mut logger);
                        }
                    }
                    cmd if cmd.starts_with(":read") => {
                        let parts: Vec<&str> = input.split_whitespace().collect();
                        if parts.len() < 2 {
                            message("Usage: :read <file.md | directory> - Validate prose from Markdown")
                                .color(Color::Yellow)
                                .send();
                            message("Example: :read history_files/.../bio.md")
                                .color(Color::Cyan)
                                .send();
                        } else {
                            read_markdown(&validator, parts[1], &mut stats, &mut logger);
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
                    cmd if cmd == ":calc" || cmd.starts_with(":calc ") => {
                        let expr = input[":calc".len()..].trim();
                        if expr.is_empty() {
                            print_calc_help();
                        } else {
                            match lexicon_grammaticae::math::calc::evaluate(expr) {
                                Ok(out) => pulse_custom(
                                    &format!("  = {}", out),
                                    Color::Green,
                                    SoundType::Success,
                                    1,
                                ),
                                Err(e) => pulse_custom(
                                    &format!("  calc error: {}", e),
                                    Color::Red,
                                    SoundType::Error,
                                    1,
                                ),
                            }
                        }
                    }
                    cmd if cmd == ":particle" || cmd == ":particles"
                        || cmd.starts_with(":particle ") || cmd.starts_with(":particles ") =>
                    {
                        let arg = input.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
                        show_particle(&arg);
                    }
                    cmd if cmd == ":element" || cmd == ":elements"
                        || cmd.starts_with(":element ") || cmd.starts_with(":elements ") =>
                    {
                        let arg = input.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
                        show_element(&arg);
                    }
                    cmd if cmd == ":function" || cmd == ":functions"
                        || cmd.starts_with(":function ") || cmd.starts_with(":functions ") =>
                    {
                        let arg = input.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
                        show_function(&arg);
                    }
                    ":->console" => {
                        pulse_custom("🎮 Entering console mode...", Color::Cyan, SoundType::Beep, 1);
                        let mut console = Console::new();
                        console.start();
                        pulse_custom("🎮 Returned to grammar shell", Color::Cyan, SoundType::Beep, 1);
                    }
                    cmd if cmd.starts_with(":thesaurus") || cmd.starts_with(":define")
                        || cmd.starts_with(":syn") || cmd.starts_with(":ant") =>
                    {
                        let parts: Vec<&str> = input.split_whitespace().collect();
                        if parts.len() < 2 {
                            message(&format!("Usage: {} <word>", parts[0])).color(Color::Yellow).send();
                            message("Example: :thesaurus happy").color(Color::Cyan).send();
                        } else {
                            show_thesaurus(lexicon, parts[0], parts[1]);
                        }
                    }
                    _           => {
                        validate_input(&validator, input, &mut stats, &mut logger);
                    }
                }
            }
            Err(_) => break,
        }
    }
}

/// Validate a line of input that may contain more than one sentence. The input
/// is split on terminal punctuation and each sentence is validated, logged and
/// recorded independently; a single-sentence input behaves exactly as before.
/// Multi-sentence input gets a per-sentence header so the feedback blocks stay
/// readable.
fn validate_input(
    validator: &CliValidator,
    input: &str,
    stats: &mut SessionStats,
    logger: &mut ValidationLogger,
) {
    let sentences = split_sentences(input);
    let multi = sentences.len() > 1;
    for (i, sentence) in sentences.iter().enumerate() {
        if multi {
            println!(
                "{}",
                format!("── sentence {}/{}: {}", i + 1, sentences.len(), sentence)
                    .cyan()
                    .bold()
            );
        }
        let result = validator.validate_and_print(sentence);
        logger.log_validation_result(sentence, &result);
        let duration = std::time::Instant::now().elapsed().as_millis();
        stats.record(result, duration);
    }
}

fn batch_validate(validator: &CliValidator, filename: &str, stats: &mut SessionStats, settings: &Settings, logger: &mut ValidationLogger) {
    match std::fs::read_to_string(filename) {
        Ok(content) => {
            println!();
            pulse_custom(&format!("📄 Processing batch file: {}", filename), Color::Cyan, SoundType::Beep, 1);
            println!();
            
            // A line may itself hold several sentences; flatten every line into
            // its constituent sentences so each is validated on its own.
            let sentences: Vec<String> = content.lines()
                .filter(|l| !l.trim().is_empty())
                .flat_map(split_sentences)
                .collect();

            println!("  Found {} sentences to validate", sentences.len());
            println!();

            for (i, sentence) in sentences.iter().enumerate() {
                print!("  [{:>2}/{}] ", i + 1, sentences.len());
                let result = validator.validate_and_print(sentence);
                logger.log_validation_result(sentence, &result);
                let duration = std::time::Instant::now().elapsed().as_millis();
                stats.record(result, duration);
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

/// Read a Markdown file (or every `*.md` under a directory), strip it down to
/// plain prose, split it into sentences, and validate each one — letting the
/// shell ingest Markdown corpora (e.g. the `.mdeb` history files) directly. The
/// heavy lifting lives in the `markdown` module; here we just drive it and feed
/// the extracted sentences through the same validator the prompt uses.
fn read_markdown(
    validator: &CliValidator,
    path: &str,
    stats: &mut SessionStats,
    logger: &mut ValidationLogger,
) {
    let p = std::path::Path::new(path);
    if !p.exists() {
        pulse_custom(&format!("Path not found: {}", path), Color::Red, SoundType::Error, 2);
        return;
    }

    // One file → one document; a directory → every *.md beneath it.
    let docs: Vec<(String, markdown::Document)> = if p.is_dir() {
        match markdown::read_dir(p) {
            Ok(list) => list
                .into_iter()
                .map(|(path, doc)| (path.display().to_string(), doc))
                .collect(),
            Err(e) => {
                pulse_custom(&format!("Error reading directory: {}", e), Color::Red, SoundType::Error, 2);
                return;
            }
        }
    } else {
        match markdown::read_file(p) {
            Ok(doc) => vec![(path.to_string(), doc)],
            Err(e) => {
                pulse_custom(&format!("Error reading file: {}", e), Color::Red, SoundType::Error, 2);
                return;
            }
        }
    };

    println!();
    pulse_custom(&format!("📖 Reading Markdown: {}", path), Color::Cyan, SoundType::Beep, 1);
    println!();

    for (label, doc) in &docs {
        if docs.len() > 1 {
            println!("{}", format!("── {}", label).cyan().bold());
        }
        if let Some(title) = &doc.title {
            println!("  {} {}", "Title:".cyan(), title);
        }
        if !doc.tags.is_empty() {
            println!("  {} {}", "Tags:".cyan(), doc.tags.join(", "));
        }
        println!(
            "  {} {} sentence(s), {} word(s)",
            "📄".cyan(),
            doc.sentences.len(),
            doc.word_count()
        );
        println!();

        for (i, sentence) in doc.sentences.iter().enumerate() {
            print!("  [{:>3}/{}] ", i + 1, doc.sentences.len());
            let result = validator.validate_and_print(sentence);
            // When logging is on, valid sentences stay visible to the user but are
            // neither logged nor tallied, so the log/stats focus on prose that
            // needs attention.
            if logger.is_enabled() && matches!(result, ValidationResult::Valid) {
                continue;
            }
            logger.log_validation_result(sentence, &result);
            let duration = std::time::Instant::now().elapsed().as_millis();
            stats.record(result, duration);
        }
        println!();
    }

    pulse_custom("✅ Markdown read complete!", Color::Green, SoundType::Success, 2);
    stats.display();
}

fn run_tests(lexicon: &Lexicon) {
    let validator = CliValidator::new(lexicon);
    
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
        ("What am I?", true),
        ("What am I", true),
        ("What are you?", true),
        ("What are you", true),
        ("Where is the station?", true),
        ("Where the station is?", false),
        ("I have two cats.", true),
        ("I have one cat.", true),
        ("I have one cats.", false),
        ("I have two cat.", false),
        ("She ate three apples.", true),
        ("He is first in line.", true),
        ("Give me half of the pizza.", true),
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
    
    for (sentence, expected_valid) in test_sentences {
        let is_valid = validator.is_valid(sentence);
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

// Helper trait for logger
trait ValidationLoggerExt {
    fn log_validation_result(&mut self, sentence: &str, result: &ValidationResult);
}

impl ValidationLoggerExt for ValidationLogger {
    fn log_validation_result(&mut self, sentence: &str, result: &ValidationResult) {
        match result {
            ValidationResult::Valid => self.log_valid(sentence),
            ValidationResult::Error => self.log_invalid(sentence),
            ValidationResult::Warning => self.log_warning(sentence),
        }
    }
}

/// Render dictionary/thesaurus output for a word. `command` selects which facet
/// to show: `:define` → definitions only, `:syn` → synonyms only, `:ant` →
/// antonyms only, `:thesaurus` → everything.
fn show_thesaurus(lexicon: &Lexicon, command: &str, word: &str) {
    let entry = match lexicon.thesaurus(word) {
        Some(e) => e,
        None => {
            pulse_custom(&format!("No dictionary/thesaurus entry for '{}'", word),
                Color::Yellow, SoundType::Warning, 2);
            let suggestions = lexicon.suggest_corrections(word);
            if !suggestions.is_empty() {
                message(&format!("Did you mean: {}?", suggestions.join(", ")))
                    .color(Color::Cyan).send();
            }
            return;
        }
    };

    let show_defs = matches!(command, ":define" | ":thesaurus");
    let show_syn  = matches!(command, ":syn" | ":thesaurus");
    let show_ant  = matches!(command, ":ant" | ":thesaurus");

    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("  {} {}", "📖".cyan(), word.bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());

    if show_defs {
        let defs = entry.definitions();
        if defs.is_empty() {
            println!("  {}", "(no definition on file)".dimmed());
        } else {
            for (pos, def) in defs {
                let pos_label = format!("{:?}", pos).to_lowercase();
                println!("  {} {}", format!("({})", pos_label).magenta(), def);
            }
        }
    }

    if show_syn {
        let syns = entry.synonyms();
        if syns.is_empty() {
            println!("  {} {}", "Synonyms:".green().bold(), "—".dimmed());
        } else {
            println!("  {} {}", "Synonyms:".green().bold(), syns.join(", "));
        }
    }

    if show_ant {
        let ants = entry.antonyms();
        if ants.is_empty() {
            println!("  {} {}", "Antonyms:".red().bold(), "—".dimmed());
        } else {
            println!("  {} {}", "Antonyms:".red().bold(), ants.join(", "));
        }
    }

    if command == ":thesaurus" {
        if !entry.hypernyms.is_empty() {
            println!("  {} {}", "Broader:".cyan().bold(), entry.hypernyms.join(", "));
        }
        // Full ancestor chain to the taxonomy root, shown when it goes deeper
        // than the immediate parents (e.g. dog → mammal → animal → organism).
        if entry.ancestors.len() > entry.hypernyms.len() {
            let chain = std::iter::once(entry.word.clone())
                .chain(entry.ancestors.iter().cloned())
                .collect::<Vec<_>>()
                .join(" → ");
            println!("  {} {}", "Ancestry:".cyan().bold(), chain);
        }
        if !entry.hyponyms.is_empty() {
            println!("  {} {}", "Kinds:".cyan().bold(), entry.hyponyms.join(", "));
        }
        if !entry.part_of.is_empty() {
            println!("  {} {}", "Part of:".magenta().bold(), entry.part_of.join(", "));
        }
        if !entry.parts.is_empty() {
            println!("  {} {}", "Parts:".magenta().bold(), entry.parts.join(", "));
        }
        if !entry.related.is_empty() {
            println!("  {} {}", "Related:".blue().bold(), entry.related.join(", "));
        }
    }

    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
}

fn print_calc_help() {
    println!();
    println!("{}", "──────────────────  :calc  ──────────────────".cyan());
    message("Algebraic calculator & calculus engine. Usage: :calc <expression>").send();
    println!();
    println!("  {}  :calc 2*(3+4)                 → 14", "▶".green());
    println!("  {}  :calc x + 2x + 1              → 3*x + 1", "▶".green());
    println!("  {}  :calc expand (x+1)^2          → x^2 + 2*x + 1", "▶".green());
    println!("  {}  :calc solve 2x + 3 = 7        → x = 2", "▶".green());
    println!("  {}  :calc d/dx x^2                → 2*x", "▶".green());
    println!("  {}  :calc diff x*sin(x)           → sin(x) + x*cos(x)", "▶".green());
    println!("  {}  :calc integrate x^2           → x^3/3 + C", "▶".green());
    println!("  {}  :calc integrate x^2 from 0 to 1   → 0.333333", "▶".green());
    println!("  {}  :calc lim x->0 sin(x)/x       → 1", "▶".green());
    println!("  {}  :calc taylor exp(x) order 5   → 1 + x + x^2/2 + ...", "▶".green());
    println!();
    message("Constants: pi, e, tau   Functions: sin cos tan ln log exp sqrt asin atan sinh ...").send();
    println!();
}

/// `:particle` — list the particle knowledge base, or describe one particle.
fn show_particle(arg: &str) {
    use lexi::science::{particles, Family};

    if arg.is_empty() {
        println!("  {}", "Particles in the knowledge base".cyan().bold());
        let groups = [
            (Family::Quark, "Quarks"),
            (Family::Lepton, "Leptons"),
            (Family::GaugeBoson, "Gauge bosons (force carriers)"),
            (Family::ScalarBoson, "Scalar bosons"),
            (Family::Baryon, "Baryons (composite)"),
            (Family::Meson, "Mesons (composite)"),
        ];
        for (family, title) in groups {
            let ps = particles::by_family(family);
            if ps.is_empty() {
                continue;
            }
            println!("  {}", title.yellow());
            for p in ps {
                let flag = if p.is_theoretical() {
                    "  ⚠ theoretical".yellow().to_string()
                } else {
                    String::new()
                };
                println!("    {} {}{}", p.symbol.green(), p.name, flag);
            }
        }
        println!("  {} {}", "→".dimmed(), "':particle <name>' for details".dimmed());
        return;
    }

    match particles::get(arg) {
        Some(p) => {
            let icon = if p.is_theoretical() { "🔭" } else { "🔬" };
            println!("  {} {}", icon, p.describe().replace('\n', "\n  "));
        }
        None => {
            message(&format!("Unknown particle: '{}'", arg)).color(Color::Yellow).send();
            message("Type ':particle' to list them.").color(Color::Cyan).send();
        }
    }
}

/// `:element` — describe a chemical element, or summarise the periodic table.
fn show_element(arg: &str) {
    use lexi::science::chemistry::{elements, Category};

    if arg.is_empty() {
        let all = elements::all();
        println!(
            "  {} ({} elements)",
            "Periodic table".cyan().bold(),
            all.len()
        );
        let categories = [
            (Category::AlkaliMetal, "alkali metals"),
            (Category::AlkalineEarthMetal, "alkaline earth metals"),
            (Category::TransitionMetal, "transition metals"),
            (Category::PostTransitionMetal, "post-transition metals"),
            (Category::Metalloid, "metalloids"),
            (Category::Nonmetal, "reactive nonmetals"),
            (Category::Halogen, "halogens"),
            (Category::NobleGas, "noble gases"),
            (Category::Lanthanide, "lanthanides"),
            (Category::Actinide, "actinides"),
        ];
        for (cat, title) in categories {
            let n = elements::by_category(cat).len();
            println!("    {:>2}  {}", n.to_string().green(), title);
        }
        println!(
            "  {} {}",
            "→".dimmed(),
            "look up by symbol, name, or number:  :element O   :element gold   :element 26".dimmed()
        );
        return;
    }

    match elements::get(arg) {
        Some(e) => {
            let icon = if e.is_radioactive() { "☢" } else { "⚗" };
            println!("  {} {}", icon, e.describe().replace('\n', "\n  "));
        }
        None => {
            message(&format!("Unknown element: '{}'", arg)).color(Color::Yellow).send();
            message("Type ':element' for the periodic table summary.").color(Color::Cyan).send();
        }
    }
}

/// `:function` — explain a function word, or list the closed-class inventory by
/// category. Shows the word's grammatical job, what it licenses, and its
/// near-synonyms/contrasts, so a reader can see WHY the engine would choose it.
fn show_function(arg: &str) {
    use lexicon_grammaticae::function_words::{self, Category};

    if arg.is_empty() {
        println!("  {}", "Function words in the knowledge base".cyan().bold());
        let groups = [
            (Category::Modal, "Modals"),
            (Category::Auxiliary, "Auxiliaries (do / have / be)"),
            (Category::Coordinator, "Coordinating conjunctions"),
            (Category::Subordinator, "Subordinating conjunctions"),
            (Category::Correlative, "Correlative conjunctions"),
            (Category::ConjunctiveAdverb, "Conjunctive adverbs"),
            (Category::Determiner, "Determiners / quantifiers"),
            (Category::Preposition, "Prepositions"),
            (Category::Pronoun, "Pronouns"),
            (Category::Expletive, "Expletives"),
            (Category::Degree, "Degree words"),
            (Category::FocusAdverb, "Focusing adverbs"),
            (Category::Negator, "Negators"),
            (Category::InfinitiveMarker, "Infinitive marker"),
            (Category::WhWord, "Wh-words"),
        ];
        for (cat, title) in groups {
            let ws = function_words::by_category(cat);
            if ws.is_empty() {
                continue;
            }
            println!("  {}", title.yellow());
            let joined: Vec<&str> = ws.iter().map(|w| w.word).collect();
            println!("    {}", joined.join(", ").green());
        }
        println!("  {} {}", "→".dimmed(), "':function <word>' for details (e.g. :function unless)".dimmed());
        return;
    }

    let readings = function_words::get_all(arg);
    if readings.is_empty() {
        message(&format!("Not a function word: '{}'", arg)).color(Color::Yellow).send();
        message("Type ':function' to list them. (Open-class words like 'return' aren't function words — try :define.)")
            .color(Color::Cyan).send();
        return;
    }
    for r in readings {
        println!("  🔧 {}", r.describe().replace('\n', "\n  "));
    }
}

fn print_help() {
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("{}", "                     COMMAND HELP".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
    message("").colored_text("Type one or more sentences to validate them.", Color::White).send();
    println!();
    message("Status indicators (one beep per pulse):").send();
    pulse_custom("  ✓ VALID", Color::Green, SoundType::Success, 1);
    pulse_custom("  ⚠ WARN", Color::Yellow, SoundType::Warning, 1);
    pulse_custom("  ✗ ERROR", Color::Red, SoundType::Error, 1);
    println!();
    message("Commands:").send();
    println!("  {} :list      — show all words in lexicon", "▶".green());
    println!("  {} :stats     — show lexicon statistics", "▶".green());
    println!("  {} :patterns  — show all grammar patterns", "▶".green());
    println!("  {} :advanced  — show advanced multi-clause patterns", "▶".green());
    println!("  {} :audio     — toggle audio feedback", "▶".green());
    println!("  {} :speed     — show/adjust animation speeds", "▶".green());
    println!("  {} :session   — show session statistics", "▶".green());
    println!("  {} :clear     — clear word type cache", "▶".green());
    println!("  {} :reset     — reset session statistics", "▶".green());
    println!("  {} :verbose   — toggle verbose output", "▶".green());
    println!("  {} :export    — toggle auto-export to file", "▶".green());
    println!("  {} :export-ml — export ML training data to JSON", "▶".green());
    println!("  {} :feature-vector — show feature vector for a word", "▶".green());
    println!("  {} :debug-what — debug 'what are you' pattern matching", "▶".green());
    println!("  {} :test      — run validation tests", "▶".green());
    println!("  {} :batch     — validate sentences from a file", "▶".green());
    println!("  {} :read      — read a Markdown file/dir and validate its prose", "▶".green());
    println!("  {} :suggest   — show spelling suggestions", "▶".green());
    println!("  {} :thesaurus — define + synonyms/antonyms + broader/parts for a word", "▶".green());
    println!("  {} :define    — dictionary definition(s) for a word", "▶".green());
    println!("  {} :syn       — synonyms for a word", "▶".green());
    println!("  {} :ant       — antonyms for a word", "▶".green());
    println!("  {} :log       — logging commands", "▶".green());
    println!("  {} :calc      — algebraic calculator + calculus (type :calc for help)", "▶".green());
    println!("  {} :particle  — list particles, or ':particle <name>' for details", "▶".green());
    println!("  {} :element   — periodic table; ':element <symbol|name|number>' for details", "▶".green());
    println!("  {} :function  — list function words, or ':function <word>' for its grammatical job", "▶".green());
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
    println!("  • Export ML training data with {}", ":export-ml".yellow());
    println!("  • View word feature vectors with {}", ":feature-vector".yellow());
    println!("  • Debug pattern matching with {}", ":debug-what".yellow());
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
                    pulse_custom("Invalid speed value", Color::Red, SoundType::Error, 2);
                }
            }
            "t" => {
                pulse_custom("Testing sounds...", Color::Cyan, SoundType::Beep, 1);
                sleep(Duration::from_millis(300));
                pulse_custom("✓ Success beep", Color::Green, SoundType::Success, 1);
                sleep(Duration::from_millis(300));
                pulse_custom("⚠ Warning beep", Color::Yellow, SoundType::Warning, 1);
                sleep(Duration::from_millis(300));
                pulse_custom("✗ Error beep", Color::Red, SoundType::Error, 1);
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
                    pulse_custom("Invalid speed value", Color::Red, SoundType::Error, 2);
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