// src/lexicon/semantics/mod.rs - Semantic analysis (part of lexicon)

mod word_meaning;
mod semantic_fields;
mod sentiment;
pub(crate) mod coherence;
mod wordnet;

pub use word_meaning::{WordMeaning, WordMeaningDB};
pub use semantic_fields::{SemanticField, get_semantic_field, are_compatible, related_words};
pub use sentiment::{SentimentAnalyzer, Sentiment};
pub(crate) use coherence::resolved_field;
pub use coherence::{CoherenceChecker, CoherenceResult, debug_resolution};
pub(crate) use coherence::has_animacy_opinion;
pub use wordnet::WordNet;

use crate::lexicon::Lexicon;

#[derive(Debug, Clone)]
pub struct WordAnalysis {
    pub word: String,
    pub meaning: Option<String>,
    pub semantic_field: Option<SemanticField>,
    pub sentiment: f32,
}

#[derive(Debug, Clone)]
pub struct SemanticResult {
    pub words: Vec<WordAnalysis>,
    pub sentiment: Sentiment,
    pub coherence: CoherenceResult,
    pub semantic_fields: Vec<SemanticField>,
}

/// Semantic analyzer that uses the lexicon for word meanings
pub struct SemanticAnalyzer {
    word_meanings: WordMeaningDB,
    sentiment: SentimentAnalyzer,
    coherence: CoherenceChecker,
    wordnet: WordNet,
}

impl SemanticAnalyzer {
    /// The lexicon is taken but not retained: every stage below resolves
    /// through the thesaurus and the taxonomy instead, and storing it meant
    /// every analyzer held a full clone of a 100k-word lexicon it never read.
    /// The parameter stays so callers are unaffected.
    pub fn new(_lexicon: Lexicon) -> Self {
        Self {
            word_meanings: WordMeaningDB::new(),
            sentiment: SentimentAnalyzer::new(),
            coherence: CoherenceChecker::new(),
            wordnet: WordNet::new(),
        }
    }
    
    /// Analyze the semantic meaning of a sentence
    pub fn analyze(&self, sentence: &str) -> SemanticResult {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        
        SemanticResult {
            words: words.iter().map(|w| self.analyze_word(w)).collect(),
            sentiment: self.sentiment.analyze(sentence),
            coherence: self.coherence.check(sentence),
            semantic_fields: self.extract_semantic_fields(&words),
        }
    }
    
    /// Tag-aware semantic sense check, driven by the validator's resolved POS
    /// tags. Returns None when there is no subject + action-verb pair to judge.
    pub fn coherence_tagged(
        &self,
        words: &[String],
        tags: &[crate::lexicon::WordType],
    ) -> Option<CoherenceResult> {
        self.coherence.check_tagged(words, tags)
    }

    /// Check if a sentence is semantically plausible
    pub fn is_plausible(&self, sentence: &str) -> bool {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        
        // Check for subject-verb semantic compatibility
        if words.len() >= 2 {
            if let (Some(subj), Some(verb)) = (words.first(), words.get(1)) {
                if !self.coherence.subject_verb_compatible(subj, verb) {
                    return false;
                }
            }
        }
        
        self.coherence.check(sentence).plausibility > 0.5
    }
    
    fn analyze_word(&self, word: &str) -> WordAnalysis {
        WordAnalysis {
            word: word.to_string(),
            meaning: self.word_meanings.get(word),
            semantic_field: self.wordnet.get_semantic_field(word),
            sentiment: self.sentiment.analyze_word(word),
        }
    }
    
    fn extract_semantic_fields(&self, words: &[&str]) -> Vec<SemanticField> {
        use std::collections::HashSet;
        let mut fields = HashSet::new();
        for word in words {
            if let Some(field) = self.wordnet.get_semantic_field(word) {
                fields.insert(field);
            }
        }
        fields.into_iter().collect()
    }
}