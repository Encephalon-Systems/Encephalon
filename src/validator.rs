// src/validator.rs - Grammar validation logic (library-friendly)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use crate::utils::{split_words, downcase_atom};

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationResult {
    Valid,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ValidationDetails {
    pub result: ValidationResult,
    pub words: Vec<String>,
    pub tags: Vec<WordType>,
    pub matched_patterns: Vec<String>,
    pub is_question: bool,
    pub is_negative: bool,
    pub is_exclamation: bool,
    pub complexity: f64,
    pub duration_ms: u128,
}

pub struct Validator<'a> {
    pub lexicon: &'a Lexicon,
}

impl<'a> Validator<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self { lexicon }
    }

    /// Validate a sentence and return detailed results
    pub fn validate(&self, sentence: &str) -> ValidationDetails {
        let start = std::time::Instant::now();
        let lower = downcase_atom(sentence);
        let words = split_words(&lower);
        
        if words.is_empty() {
            return ValidationDetails {
                result: ValidationResult::Error,
                words: vec![],
                tags: vec![],
                matched_patterns: vec![],
                is_question: false,
                is_negative: false,
                is_exclamation: false,
                complexity: 0.0,
                duration_ms: start.elapsed().as_millis(),
            };
        }

        // Tag every word using context-aware lookup
        let tagged: Vec<WordType> = words.iter().enumerate()
            .map(|(i, w)| {
                let prev = i.checked_sub(1).map(|j| words[j].as_str());
                let next = words.get(i + 1).map(|s| s.as_str());
                self.lexicon.get_type_with_context(w, prev, next)
            })
            .collect();

        // Detect sentence type
        let trimmed = sentence.trim();
        let has_question_mark = trimmed.ends_with('?');
        let lower_trimmed = trimmed.to_lowercase();
        
        let is_question_word_start = lower_trimmed.starts_with("what ") ||
                                      lower_trimmed.starts_with("where ") ||
                                      lower_trimmed.starts_with("when ") ||
                                      lower_trimmed.starts_with("why ") ||
                                      lower_trimmed.starts_with("who ") ||
                                      lower_trimmed.starts_with("whom ") ||
                                      lower_trimmed.starts_with("whose ") ||
                                      lower_trimmed.starts_with("which ") ||
                                      lower_trimmed.starts_with("how ") ||
                                      lower_trimmed.starts_with("what?") ||
                                      lower_trimmed.starts_with("where?") ||
                                      lower_trimmed.starts_with("when?") ||
                                      lower_trimmed.starts_with("why?") ||
                                      lower_trimmed.starts_with("who?") ||
                                      lower_trimmed.starts_with("how?") ||
                                      lower_trimmed == "what" ||
                                      lower_trimmed == "where" ||
                                      lower_trimmed == "when" ||
                                      lower_trimmed == "why" ||
                                      lower_trimmed == "who" ||
                                      lower_trimmed == "how";
        
        let is_question = has_question_mark || is_question_word_start;
        let is_exclamation = trimmed.ends_with('!');
        let lower_sentence = sentence.to_lowercase();
        let is_negative = lower_sentence.contains(" not ") || 
                          lower_sentence.contains("n't") ||
                          lower_sentence.starts_with("not ") ||
                          lower_sentence.contains(" never ") ||
                          lower_sentence.contains(" no ");
        let is_short_input = words.len() <= 2;
        
        // Match patterns based on sentence type
        let pattern_matches = if is_question {
            // Questions: only match question patterns
            self.lexicon.match_question_pattern(&words)
        } else if is_negative {
            // Negatives: try negative patterns first, then sentence patterns
            let n_matches = self.lexicon.match_negative_pattern(&words);
            if !n_matches.is_empty() {
                n_matches
            } else {
                self.lexicon.match_sentence_pattern(&words)
            }
        } else {
            // Declarative: try sentence patterns first
            let s_matches = self.lexicon.match_sentence_pattern(&words);
            if !s_matches.is_empty() {
                s_matches
            } else {
                // Try ValidFragment patterns (for noun phrases like "what you are")
                let valid_fragment_matches = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment);
                if !valid_fragment_matches.is_empty() {
                    valid_fragment_matches
                } else {
                    // Then try regular fragments
                    let fragment_matches = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment);
                    if !fragment_matches.is_empty() {
                        fragment_matches
                    } else if is_short_input {
                        // For short inputs, try ValidFragment again as fallback
                        self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment)
                    } else {
                        // Finally try any non-error pattern
                        self.lexicon.match_non_error_pattern(&words)
                    }
                }
            }
        };
        
        let has_unknowns = tagged.iter().any(|t| *t == WordType::Unknown);
        let has_match = !pattern_matches.is_empty();
        
        let result = if !has_unknowns && has_match {
            ValidationResult::Valid
        } else if has_unknowns {
            ValidationResult::Warning
        } else {
            ValidationResult::Error
        };
        
        let complexity = self.calculate_complexity(&words, &tagged);
        
        ValidationDetails {
            result,
            words,
            tags: tagged,
            matched_patterns: pattern_matches,
            is_question,
            is_negative,
            is_exclamation,
            complexity,
            duration_ms: start.elapsed().as_millis(),
        }
    }
    
    /// Validate and return just the result (no details)
    pub fn validate_simple(&self, sentence: &str) -> ValidationResult {
        self.validate(sentence).result
    }
    
    /// Check if a sentence would be valid (simple boolean)
    pub fn is_valid(&self, sentence: &str) -> bool {
        matches!(self.validate(sentence).result, ValidationResult::Valid)
    }
    
    /// Get diagnostic information for a sentence (without printing)
    pub fn diagnose(&self, sentence: &str) -> crate::lexicon::DiagResult {
        let lower = downcase_atom(sentence);
        let words = split_words(&lower);
        self.lexicon.diagnose(&words)
    }
    
    /// Get the matched pattern names for a sentence
    pub fn get_matched_patterns(&self, sentence: &str) -> Vec<String> {
        self.validate(sentence).matched_patterns
    }
    
    /// Get the tagged word types for a sentence
    pub fn get_tags(&self, sentence: &str) -> Vec<WordType> {
        self.validate(sentence).tags
    }
    
    fn calculate_complexity(&self, words: &[String], tagged: &[WordType]) -> f64 {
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
}