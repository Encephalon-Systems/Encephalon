// src/lexicon/semantics/coherence.rs - Semantic coherence checking

use super::semantic_fields::{get_semantic_field, are_compatible, SemanticField};

#[derive(Debug, Clone)]
pub struct CoherenceResult {
    pub plausible: bool,
    pub plausibility: f32,
    pub violations: Vec<String>,
}

pub struct CoherenceChecker;

impl CoherenceChecker {
    pub fn new() -> Self {
        Self
    }
    
    pub fn check(&self, sentence: &str) -> CoherenceResult {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        let mut violations = Vec::new();
        let mut score: f32 = 1.0;
        
        // Check subject-verb compatibility
        if words.len() >= 2 {
            let subject = words[0];
            let verb = words[1];
            
            if !self.subject_verb_compatible(subject, verb) {
                violations.push(format!("Subject '{}' and verb '{}' may be semantically incompatible", subject, verb));
                score -= 0.3;
            }
        }
        
        // Check adjective-noun compatibility
        for i in 0..words.len().saturating_sub(1) {
            let current = words[i];
            let next = words[i + 1];
            
            let field1 = get_semantic_field(current);
            let field2 = get_semantic_field(next);
            
            // Adjective-noun pairs should be compatible
            if self.is_adjective(current) && self.is_noun(next) {
                if !are_compatible(&field1, &field2) {
                    violations.push(format!("Adjective '{}' may not fit with noun '{}'", current, next));
                    score -= 0.2;
                }
            }
        }
        
        let plausibility = if score < 0.0 { 0.0 } else if score > 1.0 { 1.0 } else { score };
        
        CoherenceResult {
            plausible: plausibility > 0.5,
            plausibility,
            violations,
        }
    }
    
    pub fn subject_verb_compatible(&self, subject: &str, verb: &str) -> bool {
        let subj_field = get_semantic_field(subject);
        let verb_field = get_semantic_field(verb);
        
        // Animate subjects can perform actions
        match subj_field {
            SemanticField::Animal | SemanticField::Human => {
                matches!(verb_field, 
                    SemanticField::Movement | 
                    SemanticField::Communication | 
                    SemanticField::Creation)
            }
            SemanticField::Vehicle => {
                matches!(verb_field, SemanticField::Movement)
            }
            SemanticField::Building => {
                matches!(verb_field, SemanticField::Unknown) // Buildings don't typically act
            }
            _ => true,
        }
    }
    
    fn is_adjective(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        matches!(get_semantic_field(&lower),
            SemanticField::Emotion |
            SemanticField::Color |
            SemanticField::Shape |
            SemanticField::Quality |
            SemanticField::Quantity
        )
    }
    
    fn is_noun(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        matches!(get_semantic_field(&lower),
            SemanticField::Animal |
            SemanticField::Human |
            SemanticField::Vehicle |
            SemanticField::Building |
            SemanticField::Food |
            SemanticField::Artifact
        )
    }
}