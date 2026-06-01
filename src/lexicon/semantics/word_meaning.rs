// src/lexicon/semantics/word_meaning.rs - Word meanings and definitions

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct WordMeaning {
    pub word: String,
    pub definition: String,
    pub part_of_speech: String,
    pub examples: Vec<String>,
}

pub struct WordMeaningDB {
    meanings: HashMap<String, WordMeaning>,
}

impl WordMeaningDB {
    pub fn new() -> Self {
        let mut db = Self {
            meanings: HashMap::new(),
        };
        db.load_basic_meanings();
        db
    }
    
    fn load_basic_meanings(&mut self) {
        // Common words with definitions - convert examples to String
        let meanings: Vec<(&str, &str, &str, Vec<&str>)> = vec![
            ("run", "move at a speed faster than a walk", "verb", vec!["She runs every morning."]),
            ("walk", "move at a regular pace", "verb", vec!["He walks to work."]),
            ("happy", "feeling or showing pleasure", "adjective", vec!["She looks happy today."]),
            ("sad", "feeling or showing sorrow", "adjective", vec!["He felt sad after the news."]),
            ("big", "of considerable size", "adjective", vec!["That's a big house."]),
            ("small", "of a size that is less than normal", "adjective", vec!["She has a small dog."]),
            ("good", "to be desired or approved of", "adjective", vec!["This is a good movie."]),
            ("bad", "of poor quality or low standard", "adjective", vec!["That was a bad idea."]),
            ("love", "strong feeling of affection", "noun", vec!["She has love for her family."]),
            ("work", "activity involving mental or physical effort", "noun", vec!["He goes to work every day."]),
        ];
        
        for (word, def, pos, examples) in meanings {
            let string_examples: Vec<String> = examples.into_iter().map(|s| s.to_string()).collect();
            
            self.meanings.insert(word.to_string(), WordMeaning {
                word: word.to_string(),
                definition: def.to_string(),
                part_of_speech: pos.to_string(),
                examples: string_examples,
            });
        }
    }
    
    pub fn get(&self, word: &str) -> Option<String> {
        self.meanings.get(word).map(|m| m.definition.clone())
    }
    
    pub fn get_full(&self, word: &str) -> Option<&WordMeaning> {
        self.meanings.get(word)
    }
}