// src/lexicon/types.rs

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WordType {
    // Verbs
    VerbBase,
    VerbPl,
    VerbSg,
    VerbPast,
    VerbIng,
}

#[derive(Debug, Default, Clone)]
pub struct Lexicon {
    words: HashMap<String, Vec<WordType>>,
}

impl Lexicon {
    pub fn new() -> Self {
        Self {
            words: HashMap::new(),
        }
    }

    pub fn add_word(&mut self, word: &str, word_type: WordType) {
        self.words
            .entry(word.to_string())
            .or_insert_with(Vec::new)
            .push(word_type);
    }

    pub fn has_type(&self, word: &str, word_type: &WordType) -> bool {
        self.words
            .get(word)
            .map(|v| v.contains(word_type))
            .unwrap_or(false)
    }

    pub fn list_words_by_type(&self, word_type: &WordType) -> Vec<String> {
        self.words
            .iter()
            .filter(|(_, types)| types.contains(word_type))
            .map(|(word, _)| word.clone())
            .collect()
    }
}

// Placeholder types that were referenced
pub struct Slot;
pub enum PatternPurpose {}
pub struct Pattern;