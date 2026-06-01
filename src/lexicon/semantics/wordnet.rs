// src/lexicon/semantics/wordnet.rs - WordNet-like relationships

use super::semantic_fields::{SemanticField, get_semantic_field};
use std::collections::HashMap;

pub struct WordNet {
    synonyms: HashMap<String, Vec<String>>,
    antonyms: HashMap<String, Vec<String>>,
    hypernyms: HashMap<String, Vec<String>>,
}

impl WordNet {
    pub fn new() -> Self {
        let mut wn = Self {
            synonyms: HashMap::new(),
            antonyms: HashMap::new(),
            hypernyms: HashMap::new(),
        };
        wn.load_basic_relations();
        wn
    }
    
    fn load_basic_relations(&mut self) {
        // Synonyms
        self.synonyms.insert("happy".to_string(), vec!["joyful".to_string(), "cheerful".to_string(), "glad".to_string()]);
        self.synonyms.insert("sad".to_string(), vec!["unhappy".to_string(), "sorrowful".to_string(), "gloomy".to_string()]);
        self.synonyms.insert("big".to_string(), vec!["large".to_string(), "huge".to_string(), "enormous".to_string()]);
        self.synonyms.insert("small".to_string(), vec!["little".to_string(), "tiny".to_string(), "miniature".to_string()]);
        self.synonyms.insert("run".to_string(), vec!["sprint".to_string(), "dash".to_string(), "jog".to_string()]);
        self.synonyms.insert("walk".to_string(), vec!["stroll".to_string(), "amble".to_string(), "saunter".to_string()]);
        self.synonyms.insert("good".to_string(), vec!["excellent".to_string(), "great".to_string(), "fine".to_string()]);
        self.synonyms.insert("bad".to_string(), vec!["poor".to_string(), "terrible".to_string(), "awful".to_string()]);
        
        // Antonyms
        self.antonyms.insert("happy".to_string(), vec!["sad".to_string(), "unhappy".to_string()]);
        self.antonyms.insert("big".to_string(), vec!["small".to_string(), "tiny".to_string()]);
        self.antonyms.insert("good".to_string(), vec!["bad".to_string(), "poor".to_string()]);
        self.antonyms.insert("fast".to_string(), vec!["slow".to_string()]);
        self.antonyms.insert("hot".to_string(), vec!["cold".to_string()]);
        
        // Hypernyms (is-a relationships)
        self.hypernyms.insert("dog".to_string(), vec!["animal".to_string(), "mammal".to_string()]);
        self.hypernyms.insert("cat".to_string(), vec!["animal".to_string(), "mammal".to_string()]);
        self.hypernyms.insert("car".to_string(), vec!["vehicle".to_string()]);
        self.hypernyms.insert("apple".to_string(), vec!["fruit".to_string()]);
        self.hypernyms.insert("run".to_string(), vec!["move".to_string()]);
    }
    
    pub fn get_synonyms(&self, word: &str) -> Vec<String> {
        self.synonyms.get(word).cloned().unwrap_or_default()
    }
    
    pub fn get_antonyms(&self, word: &str) -> Vec<String> {
        self.antonyms.get(word).cloned().unwrap_or_default()
    }
    
    pub fn get_hypernyms(&self, word: &str) -> Vec<String> {
        self.hypernyms.get(word).cloned().unwrap_or_default()
    }
    
    pub fn get_semantic_field(&self, word: &str) -> Option<SemanticField> {
        let field = get_semantic_field(word);
        if matches!(field, SemanticField::Unknown) {
            None
        } else {
            Some(field)
        }
    }
}