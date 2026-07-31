// src/validator_cli.rs - CLI-specific formatting for validator output

use colored::*;
use lexicon_grammaticae::validator::{Validator, ValidationResult, ValidationDetails};
use lexicon_grammaticae::lexicon::WordType;
use messagio::{pulse_custom, message, SoundType, Color};
use std::io::Write;

pub struct CliValidator<'a> {
    validator: Validator<'a>,
}

impl<'a> CliValidator<'a> {
    pub fn new(lexicon: &'a lexicon_grammaticae::lexicon::Lexicon) -> Self {
        Self {
            validator: Validator::new(lexicon),
        }
    }
    
    /// Validate and print formatted output (for CLI)
    pub fn validate_and_print(&self, sentence: &str) -> ValidationResult {
        let details = self.validator.validate(sentence);
        
        // Status line
        match details.result {
            ValidationResult::Valid => {
                pulse_custom(&format!("  {}", status_valid()), Color::Green, SoundType::Success, 2);
            }
            ValidationResult::Warning => {
                pulse_custom(&format!("  {} Unknown words detected", status_warn()), Color::Yellow, SoundType::Warning, 3);
            }
            ValidationResult::Error => {
                if details.grammar_issues.is_empty() {
                    pulse_error_enhanced(&format!("  {}!!! No pattern match !!!", status_error()), 3);
                } else {
                    pulse_error_enhanced(&format!("  {} Grammar error", status_error()), 3);
                }
            }
        }

        // Truth checker — gated behind the grammar validator. It fires only on a
        // statement the validator already accepted as arithmetic, so a malformed
        // claim never reaches it. A well-formed-but-false equation like
        // "2 + 2 = 5" validates grammatically yet is reported false here.
        if details.matched_patterns.iter().any(|p| p == "arithmetic_statement") {
            if let Some(t) = lexicon_grammaticae::math::check_arithmetic_truth(&details.words) {
                use lexicon_grammaticae::math::calc::fmt_num;
                if t.holds {
                    pulse_custom(
                        &format!("  🧮 Truth: {} ({} = {})", "✓ true".green(), fmt_num(t.lhs), fmt_num(t.rhs)),
                        Color::Green,
                        SoundType::Success,
                        1,
                    );
                } else {
                    pulse_custom(
                        &format!("  🧮 Truth: {} (left {} ≠ right {})", "✗ false".red(), fmt_num(t.lhs), fmt_num(t.rhs)),
                        Color::Red,
                        SoundType::Error,
                        1,
                    );
                }
            }
        }

        // Grammar issues (article errors, intransitive-verb misuse, etc.)
        for issue in &details.grammar_issues {
            message(&format!("  ⚠ {}", issue))
                .color(Color::Yellow)
                .send();
        }
        
        // Tagged word breakdown
        print!("     ");
        for (word, tag) in details.words.iter().zip(&details.tags) {
            if *tag == WordType::Unknown {
                print!("{}  ", format!("{}[⚠?]", word).yellow().bold());
            } else if matches!(details.result, ValidationResult::Error) && !details.words.iter().any(|t| details.tags[details.words.iter().position(|w| w == t).unwrap()] == WordType::Unknown) {
                print!("{}[{}]  ", format!("{}", word).red().bold(), abbrev(tag));
            } else {
                print!("{}[{}]  ", word.cyan(), abbrev(tag).dimmed());
            }
        }
        println!();
        
        // Pattern match feedback
        if !details.matched_patterns.is_empty() {
            message("✓ Pattern matched: ")
                .colored_text(&details.matched_patterns.join(", "), Color::Cyan)
                .with_sound(SoundType::Success)
                .send();
        } else {
            let diag = self.validator.diagnose(sentence);
            
            if !diag.unknown.is_empty() {
                message("⚠ Unknown words detected: ")
                    .colored_text(&diag.unknown.join(", "), Color::Yellow)
                    .with_sound(SoundType::Warning)
                    .send();
                
                for unknown in &diag.unknown {
                    let suggestions = self.validator.lexicon.suggest_corrections(unknown);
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
        
        // Semantic info if available
        if let Some(semantic) = &details.semantic {
            let sentiment_icon = match semantic.sentiment {
                lexicon_grammaticae::validator::Sentiment::Positive => "😊",
                lexicon_grammaticae::validator::Sentiment::Negative => "😔",
                lexicon_grammaticae::validator::Sentiment::Neutral => "😐",
                lexicon_grammaticae::validator::Sentiment::Mixed => "🤔",
            };
            println!("  {} Sentiment: {:?}", sentiment_icon, semantic.sentiment);
        }

        // Sense check — the tag-aware semantic stage, present only for sentences
        // that passed grammar validation and had a subject + action verb to
        // judge. A grammatical sentence that doesn't make sense is flagged here.
        if let Some(sense) = &details.sense {
            if sense.plausible {
                println!("  {} Sense: {}", "🧠".cyan(), "✓ plausible".green());
            } else {
                pulse_custom(&format!("  🧠 Sense: {}", "⚠ implausible".yellow()), Color::Yellow, SoundType::Warning, 1);
                for violation in &sense.violations {
                    println!("     {} {}", "⚠".yellow(), violation.yellow());
                }
            }
        }

        // Complexity score
        if details.complexity > 5.0 {
            println!("  {} Sentence complexity: {:.1}/10 {}", "📊".cyan(), details.complexity, "(complex)".red());
        } else if details.complexity > 2.0 {
            println!("  {} Sentence complexity: {:.1}/10 {}", "📊".cyan(), details.complexity, "(moderate)".yellow());
        } else {
            println!("  {} Sentence complexity: {:.1}/10 {}", "📊".cyan(), details.complexity, "(simple)".green());
        }
        
        println!();
        
        details.result
    }
    
    /// Check if a sentence is valid (simple)
    pub fn is_valid(&self, sentence: &str) -> bool {
        self.validator.is_valid(sentence)
    }
}

// Helper functions for formatting
fn abbrev(t: &WordType) -> &'static str {
    match t {
        WordType::Determiner  => "Det",
        WordType::QuestionWord => "Q",
        WordType::NounSg      => "N.sg",
        WordType::NounPl      => "N.pl",
        WordType::ProperNoun  => "Name",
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

fn pulse_error_enhanced(text: &str, times: usize) {
    let pulse_speed = 150;
    
    for i in 0..times {
        print!("\r");
        for _ in 0..text.len() + 5 {
            print!(" ");
        }
        print!("\r");
        
        print!("\r{}", text.color(Color::BrightRed).bold().to_string());
        std::io::stdout().flush().unwrap();
        
        let _ = messagio::play_error_sound();
        
        if i < times - 1 {
            std::thread::sleep(std::time::Duration::from_millis(pulse_speed));
            print!("\r{}", text.color(Color::Red).dimmed().to_string());
            std::io::stdout().flush().unwrap();
            std::thread::sleep(std::time::Duration::from_millis(pulse_speed));
        }
    }
    println!();
}

fn pulse_warning_enhanced(text: &str, times: usize) {
    let pulse_speed = 150;
    
    for i in 0..times {
        print!("\r{}", text.color(Color::BrightYellow).bold().to_string());
        std::io::stdout().flush().unwrap();
        let _ = messagio::play_warning_sound();
        
        if i < times - 1 {
            std::thread::sleep(std::time::Duration::from_millis(pulse_speed));
            print!("\r{}", text.color(Color::Yellow).dimmed().to_string());
            std::io::stdout().flush().unwrap();
            std::thread::sleep(std::time::Duration::from_millis(pulse_speed));
        }
    }
    println!();
}