// main.rs - Grammar Validation Shell with Enhanced Error Pulsing

mod lexicon;
mod patterns;
mod utils;

use std::io::{self, Write};
use lexicon::{Lexicon, WordType};
use patterns::init_patterns;
use utils::{split_words, downcase_atom};

use colored::*;
use messagio::{
    load_config, apply_config, enable_sound, disable_sound, 
    get_pulse_speed_ms, set_pulse_speed_ms, get_spinner_speed_ms,
    set_spinner_speed_ms, get_beep_interval_ms,
    pulse_custom, message, spinner, SOUND_ENABLED, SoundType, Color
};
use std::thread::sleep;
use std::time::Duration;

fn main() {
    // Initialize messagio with config
    let config = load_config();
    apply_config(&config);

    // Welcome message with enhanced styling
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║            GRAMMAR VALIDATION SHELL                      ║".cyan().bold());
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
    
    println!("  📚 Total unique words: {}", lexicon.word_count());
    println!("  ─────────────────────────────────────────────");
    println!("  🔤 Verbs:     {:>4} (Pl: {}, Sg: {}, Past: {}, Ing: {}, Be: {})", 
             verb_count,
             lexicon.list_words_by_type(&WordType::VerbPl).len(),
             lexicon.list_words_by_type(&WordType::VerbSg).len(),
             lexicon.list_words_by_type(&WordType::VerbPast).len(),
             lexicon.list_words_by_type(&WordType::VerbIng).len(),
             lexicon.list_words_by_type(&WordType::VerbBe).len());
    println!("  📚 Nouns:     {:>4} (Sg: {}, Pl: {})", 
             noun_count,
             lexicon.list_words_by_type(&WordType::NounSg).len(),
             lexicon.list_words_by_type(&WordType::NounPl).len());
    println!("  🎨 Adjectives: {:>4}", adj_count);
    println!("  ⚡ Adverbs:   {:>4}", adv_count);
    println!("  📍 Prepositions: {:>3}", prep_count);
    println!("  🔗 Conjunctions: {:>3}", conj_count);
    println!("  🔍 Determiners: {:>3}", det_count);
    println!("  👤 Pronouns:  {:>4} (Subj: {}, Obj: {}, Sg3: {})",
             pronoun_count,
             lexicon.list_words_by_type(&WordType::PronounSubj).len(),
             lexicon.list_words_by_type(&WordType::PronounObj).len(),
             lexicon.list_words_by_type(&WordType::PronounSg3).len());
    println!("  ⚙️ Auxiliaries: {:>3}", aux_count);
    println!("  ❓ Question words: {:>2}", qword_count);
    println!("  ─────────────────────────────────────────────");
    println!("  📋 Total patterns: {}", lexicon.patterns.len());
    println!("{}", "════════════════════════════════════════════════════════".cyan().dimmed());
}

fn run(lexicon: &Lexicon) {
    loop {
        print!("{} ", "you >".green().bold());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() { continue; }

        match input {
            ":quit" | ":exit" => {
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
                patterns::show_patterns(lexicon);
            }
            ":audio"    => toggle_audio_menu(),
            ":speed"    => show_speed_menu(),
            ":clear"    => {
                lexicon.clear_cache();
                pulse_custom("🧹 Cache cleared!", Color::Green, SoundType::Beep, 1);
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
            _           => validate(lexicon, input),
        }
    }
}

fn validate(lexicon: &Lexicon, sentence: &str) {
    let lower = downcase_atom(sentence);
    let words = split_words(&lower);
    if words.is_empty() { return; }

    // Tag every word using context-aware lookup
    let tagged: Vec<WordType> = words.iter().enumerate()
        .map(|(i, w)| {
            let prev = i.checked_sub(1).map(|j| words[j].as_str());
            let next = words.get(i + 1).map(|s| s.as_str());
            lexicon.get_type_with_context(w, prev, next)
        })
        .collect();

    let pattern_matches = lexicon.match_pattern(&words);
    let has_unknowns = tagged.iter().any(|t| *t == WordType::Unknown);
    let has_match    = !pattern_matches.is_empty();

    // ── Status line with enhanced pulsating effects ──────────────────────────
    if !has_unknowns && has_match {
        // Success - musical pulse in green
        pulse_custom(&format!("  {}", status_valid()), Color::Green, SoundType::Success, 2);
    } else if has_unknowns {
        // Unknown words - warning pulse in yellow
        pulse_custom(&format!("  {} Unknown words detected", status_warn()), Color::Yellow, SoundType::Warning, 3);
    } else {
        // No pattern match - ENHANCED error pulse with dramatic effect
        pulse_error_enhanced(&format!("  {}!!! No pattern match !!!", status_error()), 3);
    }

    // ── Tagged word breakdown with enhanced error highlighting ────────────────
    print!("     ");
    for (word, tag) in words.iter().zip(&tagged) {
        if *tag == WordType::Unknown {
            // Unknown words - yellow warning style
            print!("{}  ", format!("{}[⚠?]", word).yellow().bold());
        } else if !has_match && !has_unknowns {
            // When there's an error but all words are known, highlight in red
            print!("{}  ", format!("{}[{}]", word, abbrev(tag)).red().bold());
        } else {
            print!("{}[{}]  ", word, abbrev(tag));
        }
    }
    println!();

    // ── Pattern match with enhanced error feedback ───────────────────────────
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
            
            // Show suggestions for unknown words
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
                // Enhanced error message with dramatic pulsing
                let error_msg = format!("✗ Closest pattern: {} — '{}' is {} but expected {}", 
                    pat, fail.word, abbrev(&fail.actual), abbrev(&fail.expected));
                
                pulse_error_enhanced(&error_msg, 2);
                
                // Highlight the problematic word
                message(&format!("  💡 Problem word: '{}'", fail.word))
                    .color(Color::Red)
                    .send();
                message(&format!("     {}", fail.friendly_message()))
                    .color(Color::Yellow)
                    .send();
            } else {
                // Pulse structure mismatch warning
                let warn_msg = format!("⚠ Closest pattern: {} — structure mismatch", pat);
                pulse_warning_enhanced(&warn_msg, 2);
            }
        } else {
            // Critical error - dramatic pulsing
            pulse_error_enhanced("✗ No close pattern found — try :patterns to see available structures", 3);
        }
    }

    println!();
}

// ============================================================================
// ENHANCED PULSING FUNCTIONS
// ============================================================================

/// Enhanced error pulsing - very dramatic, alternating between bold and dim
fn pulse_error_enhanced(text: &str, times: usize) {
    let pulse_speed = 150; // Fast pulses for urgency
    
    for i in 0..times {
        // Clear the line first for flashing effect
        print!("\r");
        for _ in 0..text.len() + 5 {
            print!(" ");
        }
        print!("\r");
        
        // Bold bright red with exclamation effect
        print!("\r{}", text.color(Color::BrightRed).bold().to_string());
        io::stdout().flush().unwrap();
        
        // Play error sound
        let _ = play_error_sound();
        
        if i < times - 1 {
            sleep(Duration::from_millis(pulse_speed));
            
            // Dim red version
            print!("\r{}", text.color(Color::Red).dimmed().to_string());
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(pulse_speed));
        }
    }
    println!();
}

/// Enhanced warning pulsing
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

/// Helper function to play error sound
fn play_error_sound() -> Result<(), String> {
    if !*SOUND_ENABLED.lock().unwrap() {
        return Ok(());
    }
    messagio::play_error_sound()
}

/// Helper function to play warning sound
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
    println!("  {} :clear     — clear word type cache", "▶".green());
    println!("  {} :suggest <word> — show spelling suggestions (e.g., :suggest recieve)", "▶".green());
    println!("  {} :quit      — exit", "▶".green());
    println!();
    message("Audio & Visual Feedback:").send();
    println!("  • Valid sentences: {} + {}", "Green pulse".green(), "single beep".green());
    println!("  • Warnings: {} + {}", "Yellow pulse".yellow(), "single warning beep".yellow());
    println!("  • Errors: {} + {}", "BRIGHT RED dramatic pulse".bright_red(), "single error beep".red());
    println!("  • Unknown words: {} with ⚠ symbol", "Warning style".yellow());
    println!("  • ONE beep per pulse - perfectly synchronized!");
    println!("  • Error pulses are extra dramatic with clearing and bright colors!");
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