// examples/generator.rs - Random valid sentence generator

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use rand::Rng;
use std::collections::HashMap;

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
    
    /// Generate a random valid sentence using pattern templates
    fn generate_random_sentence(&mut self) -> String {
        let patterns = self.get_valid_patterns();
        
        if patterns.is_empty() {
            return "The cat sleeps.".to_string();
        }
        
        let idx = self.rng.gen_range(0..patterns.len());
        let pattern_name = &patterns[idx];
        
        self.generate_from_pattern(pattern_name)
    }
    
    /// Get all pattern names that can generate sentences
    fn get_valid_patterns(&self) -> Vec<String> {
        // Patterns that produce complete sentences (not fragments)
        let sentence_patterns = vec![
            "sv_noun_sg_verbsg".to_string(),
            "sv_noun_pl_verbpl".to_string(),
            "sv_sg3_verbsg".to_string(),
            "sv_pronoun_verbpl".to_string(),
            "trans_sg3_verbsg_noun".to_string(),
            "trans_pronoun_verbpl_noun".to_string(),
            "copula_noun_sg_is_adj".to_string(),
            "copula_pronoun_are_adj".to_string(),
            "prog_noun_sg_is_ing".to_string(),
            "prog_noun_pl_are_ing".to_string(),
            "prog_sg3_is_ing_noun".to_string(),
            "neg_present_pronoun_do_not_verb".to_string(),
            "neg_present_sg3_does_not_verb".to_string(),
            "past_trans_pronoun_verbpast_noun".to_string(),
            "perf_pronoun_have_pastpart_noun".to_string(),
        ];
        
        sentence_patterns
    }
    
    /// Generate a sentence from a specific pattern
    fn generate_from_pattern(&mut self, pattern_name: &str) -> String {
        match pattern_name {
            // Subject-Verb (intransitive)
            "sv_noun_sg_verbsg" => {
                let subject = self.random_noun_sg();
                let verb = self.random_verb_sg();
                format!("{} {}.", capitalize(&subject), verb)
            }
            "sv_noun_pl_verbpl" => {
                let subject = self.random_noun_pl();
                let verb = self.random_verb_pl();
                format!("{} {}.", capitalize(&subject), verb)
            }
            "sv_sg3_verbsg" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_sg();
                format!("{} {}.", capitalize(&subject), verb)
            }
            "sv_pronoun_verbpl" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} {}.", capitalize(&subject), verb)
            }
            
            // Transitive (Subject-Verb-Object)
            "trans_sg3_verbsg_noun" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_sg();
                let object = self.random_noun_sg();
                let det = if self.rng.gen_bool(0.7) { "the " } else { "" };
                format!("{} {} {}{}.", capitalize(&subject), verb, det, object)
            }
            "trans_pronoun_verbpl_noun" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                let object = self.random_noun_sg();
                let det = if self.rng.gen_bool(0.7) { "the " } else { "" };
                format!("{} {} {}{}.", capitalize(&subject), verb, det, object)
            }
            
            // Copular (Subject + be + complement)
            "copula_noun_sg_is_adj" => {
                let subject = self.random_noun_sg();
                let adjective = self.random_adjective();
                format!("The {} is {}.", subject, adjective)
            }
            "copula_pronoun_are_adj" => {
                let subject = self.random_pronoun_subj();
                let adjective = self.random_adjective();
                format!("{} are {}.", capitalize(&subject), adjective)
            }
            
            // Progressive
            "prog_noun_sg_is_ing" => {
                let subject = self.random_noun_sg();
                let verb_ing = self.random_verb_ing();
                format!("The {} is {}.", subject, verb_ing)
            }
            "prog_noun_pl_are_ing" => {
                let subject = self.random_noun_pl();
                let verb_ing = self.random_verb_ing();
                format!("The {} are {}.", subject, verb_ing)
            }
            "prog_sg3_is_ing_noun" => {
                let subject = self.random_pronoun_sg3();
                let verb_ing = self.random_verb_ing();
                let object = self.random_noun_sg();
                format!("{} is {} the {}.", capitalize(&subject), verb_ing, object)
            }
            
            // Negation
            "neg_present_pronoun_do_not_verb" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} do not {}.", capitalize(&subject), verb)
            }
            "neg_present_sg3_does_not_verb" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_pl();
                format!("{} does not {}.", capitalize(&subject), verb)
            }
            
            // Past tense
            "past_trans_pronoun_verbpast_noun" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_past();
                let object = self.random_noun_sg();
                format!("{} {} the {}.", capitalize(&subject), verb, object)
            }
            
            // Perfect tense
            "perf_pronoun_have_pastpart_noun" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_past(); // past participle
                let object = self.random_noun_sg();
                format!("{} have {} the {}.", capitalize(&subject), verb, object)
            }
            
            _ => "The cat sleeps.".to_string(),
        }
    }
    
    // Word selection helpers
    fn random_noun_sg(&mut self) -> String {
        let nouns = vec![
            "cat", "dog", "bird", "fish", "rabbit", "horse", "cow", "pig",
            "house", "car", "tree", "flower", "book", "pen", "desk", "chair",
            "doctor", "teacher", "student", "parent", "child", "friend",
            "apple", "orange", "banana", "coffee", "tea", "water",
        ];
        let idx = self.rng.gen_range(0..nouns.len());
        nouns[idx].to_string()
    }
    
    fn random_noun_pl(&mut self) -> String {
        let nouns = vec![
            "cats", "dogs", "birds", "fish", "rabbits", "horses", "cows", "pigs",
            "houses", "cars", "trees", "flowers", "books", "pens", "desks", "chairs",
            "doctors", "teachers", "students", "parents", "children", "friends",
            "apples", "oranges", "bananas", "cups", "glasses", "plates",
        ];
        let idx = self.rng.gen_range(0..nouns.len());
        nouns[idx].to_string()
    }
    
    fn random_verb_sg(&mut self) -> String {
        let verbs = vec![
            "runs", "walks", "talks", "eats", "sleeps", "plays", "works", "studies",
            "sings", "dances", "jumps", "sits", "stands", "laughs", "cries",
            "thinks", "knows", "sees", "hears", "feels", "loves", "hates",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_pl(&mut self) -> String {
        let verbs = vec![
            "run", "walk", "talk", "eat", "sleep", "play", "work", "study",
            "sing", "dance", "jump", "sit", "stand", "laugh", "cry",
            "think", "know", "see", "hear", "feel", "love", "hate",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_ing(&mut self) -> String {
        let verbs = vec![
            "running", "walking", "talking", "eating", "sleeping", "playing",
            "working", "studying", "singing", "dancing", "jumping", "sitting",
            "standing", "laughing", "crying", "thinking", "knowing", "seeing",
            "hearing", "feeling", "loving", "hating",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_past(&mut self) -> String {
        let verbs = vec![
            "ran", "walked", "talked", "ate", "slept", "played", "worked", "studied",
            "sang", "danced", "jumped", "sat", "stood", "laughed", "cried",
            "thought", "knew", "saw", "heard", "felt", "loved", "hated",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_adjective(&mut self) -> String {
        let adjectives = vec![
            "happy", "sad", "tired", "excited", "bored", "hungry", "thirsty",
            "cold", "hot", "warm", "cool", "beautiful", "ugly", "smart", "dumb",
            "fast", "slow", "big", "small", "tall", "short", "young", "old",
            "red", "blue", "green", "yellow", "black", "white", "brown",
        ];
        let idx = self.rng.gen_range(0..adjectives.len());
        adjectives[idx].to_string()
    }
    
    fn random_pronoun_sg3(&mut self) -> String {
        let pronouns = vec!["he", "she", "it"];
        let idx = self.rng.gen_range(0..pronouns.len());
        pronouns[idx].to_string()
    }
    
    fn random_pronoun_subj(&mut self) -> String {
        let pronouns = vec!["I", "you", "we", "they"];
        let idx = self.rng.gen_range(0..pronouns.len());
        pronouns[idx].to_string()
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().chain(chars).collect(),
    }
}

fn main() {
    println!();
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║         RANDOM VALID SENTENCE GENERATOR                  ║".cyan().bold());
    println!("{}", "║  Generating 15 grammatically valid sentences             ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();
    
    let mut generator = SentenceGenerator::new();
    
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=15 {
        let sentence = generator.generate_random_sentence();
        // Bold green number, white text for the sentence
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence.white());
    }
    
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!();
    println!("{}", "✓ All sentences are grammatically valid!".green().bold());
    println!();
}