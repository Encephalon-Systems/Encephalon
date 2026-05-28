// examples/generator.rs - Simplified generator using DecisionEngine

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType, PatternPurpose};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::decisions::DecisionEngine;
use rand::Rng;

struct SentenceGenerator {
    lexicon: Lexicon,
    rng: rand::rngs::ThreadRng,
}

impl SentenceGenerator {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);
        
        Self {
            lexicon,
            rng: rand::thread_rng(),
        }
    }
    
    /// Generate a random valid sentence using ONLY sentence patterns
    fn generate_random_sentence(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Sentence)
            .map(|p| p.name.clone())
            .collect();
        
        assert!(!pattern_names.is_empty(), "No sentence patterns found in lexicon");
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random WH-question using ONLY question patterns
    fn generate_random_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Question)
            .map(|p| p.name.clone())
            .collect();
        
        assert!(!pattern_names.is_empty(), "No question patterns found in lexicon");
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random echo question using ONLY echo patterns
    fn generate_random_echo_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::EchoQuestion)
            .map(|p| p.name.clone())
            .collect();
        
        assert!(!pattern_names.is_empty(), "No echo question patterns found in lexicon");
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random negative sentence using ONLY negative patterns
    fn generate_random_negative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Negative)
            .map(|p| p.name.clone())
            .collect();
        
        assert!(!pattern_names.is_empty(), "No negative patterns found in lexicon");
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a sentence by filling pattern slots with words from the lexicon
    fn generate_from_pattern(&mut self, pattern: &lexicon_grammaticae::lexicon::Pattern) -> String {
        let mut words = Vec::new();
        let mut subject: Option<String> = None;
        
        for slot in &pattern.slots {
            // Skip optional slots 20% of the time
            if slot.optional && self.rng.gen_bool(0.2) {
                continue;
            }
            
            // Track the subject (first noun or pronoun in subject position)
            if subject.is_none() {
                let is_subject = matches!(slot.word_type,
                    WordType::NounSg | WordType::NounPl | WordType::PronounSubj | 
                    WordType::PronounSg3 | WordType::Determiner);
                
                if is_subject {
                    // Create fresh DecisionEngine for each call to avoid borrow conflicts
                    let decisions = DecisionEngine::new(&self.lexicon);
                    let word = decisions.subject.select_subject(&slot.word_type, &mut self.rng);
                    subject = Some(word.clone());
                    words.push(word);
                    continue;
                }
            }
            
            // Get word with subject context for verb agreement
            let word = self.select_word(&slot.word_type, subject.as_deref());
            words.push(word);
        }
        
        assert!(!words.is_empty(), "Pattern produced no words");
        
        // Build sentence
        let mut sentence = words.join(" ");
        
        // Add appropriate punctuation
        if pattern.purpose == PatternPurpose::Question || pattern.purpose == PatternPurpose::EchoQuestion {
            if !sentence.ends_with('?') {
                sentence.push('?');
            }
        } else {
            if !sentence.ends_with('.') && !sentence.ends_with('!') {
                sentence.push('.');
            }
        }
        
        // Capitalize first letter
        capitalize(&sentence)
    }
    
    /// Select a word based on its type, with agreement rules
    fn select_word(&mut self, word_type: &WordType, subject: Option<&str>) -> String {
        // Create fresh DecisionEngine for each call to avoid borrow conflicts
        let decisions = DecisionEngine::new(&self.lexicon);
        
        match word_type {
            WordType::VerbBe | WordType::VerbSg | WordType::VerbPl | WordType::VerbPast => {
                decisions.verb.select_verb(word_type, subject, &mut self.rng)
            }
            WordType::Determiner => {
                decisions.determiner.select_any_determiner(&mut self.rng)
            }
            _ => {
                let words = self.lexicon.list_words_by_type(word_type);
                if !words.is_empty() {
                    let idx = self.rng.gen_range(0..words.len());
                    words[idx].clone()
                } else {
                    self.fallback_word(word_type)
                }
            }
        }
    }
    
    /// Fallback words for when lexicon lookup fails
    fn fallback_word(&self, word_type: &WordType) -> String {
        match word_type {
            WordType::NounSg => "cat".to_string(),
            WordType::NounPl => "cats".to_string(),
            WordType::VerbSg => "runs".to_string(),
            WordType::VerbPl => "run".to_string(),
            WordType::VerbBe => "is".to_string(),
            WordType::VerbPast => "eaten".to_string(),
            WordType::PronounSubj => "he".to_string(),
            WordType::PronounObj => "him".to_string(),
            WordType::Adjective => "happy".to_string(),
            WordType::Adverb => "quickly".to_string(),
            WordType::Preposition => "to".to_string(),
            WordType::Conjunction => "and".to_string(),
            WordType::QuestionWord => "what".to_string(),
            WordType::Determiner => "the".to_string(),
            WordType::Number => "one".to_string(),
            WordType::Auxiliary => "can".to_string(),
            _ => "something".to_string(),
        }
    }
}

/// Capitalize the first letter of a string
fn capitalize(s: &str) -> String {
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

fn main() {
    println!();
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║         RANDOM VALID SENTENCE GENERATOR                  ║".cyan().bold());
    println!("{}", "║  Using the lexicon and pattern system                   ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();
    
    let mut generator = SentenceGenerator::new();
    
    let total_patterns = generator.lexicon.patterns.len();
    let sentence_patterns = generator.lexicon.get_sentence_patterns().len();
    let question_patterns = generator.lexicon.get_question_patterns().len();
    let neg_patterns = generator.lexicon.get_negative_patterns().len();
    let echo_patterns = generator.lexicon.get_echo_patterns().len();
    
    println!("{}", format!("✓ Loaded {} grammar patterns", total_patterns).green().bold());
    println!("   • {} sentence patterns", sentence_patterns);
    println!("   • {} question patterns", question_patterns);
    println!("   • {} negative patterns", neg_patterns);
    println!("   • {} echo patterns", echo_patterns);
    println!();
    
    // Generate 5 declarative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DECLARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_sentence();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 WH-questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " WH- QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_question();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 echo questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ECHO QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_echo_question();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 negative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NEGATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_negative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!();
    println!("{}", "✓ All sentences generated from the pattern system!".green().bold());
    println!("{}", "✓ Subject-verb agreement enforced".cyan());
    println!("{}", "✓ Correct be-verb forms (am/is/are)".cyan());
    println!("{}", "✓ Singular/plural verb matching".cyan());
    println!("{}", "✓ Only subject pronouns used as subjects".cyan());
    println!("{}", "✓ Only articles (a/an/the) as determiners in subject position".cyan());
    println!("{}", "✓ Past participles for perfect tenses".cyan());
    println!();
}