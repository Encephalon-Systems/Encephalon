// src/lexicon/semantics/sentiment.rs - Sentiment analysis

use std::collections::HashMap;
use once_cell::sync::Lazy;

#[derive(Debug, Clone, PartialEq)]
pub enum Sentiment {
    Positive,
    Negative,
    Neutral,
    Mixed,
}

impl Sentiment {
    pub fn score(&self) -> f32 {
        match self {
            Sentiment::Positive => 1.0,
            Sentiment::Negative => -1.0,
            Sentiment::Neutral => 0.0,
            Sentiment::Mixed => 0.0,
        }
    }
}

static SENTIMENT_WORDS: Lazy<HashMap<&'static str, f32>> = Lazy::new(|| {
    let mut m = HashMap::new();
    
    // Positive words
    for word in ["good", "great", "excellent", "wonderful", "amazing", "awesome", "fantastic", "beautiful", "lovely", "nice", "happy", "joy", "love", "peace", "calm", "relaxed", "excited", "hopeful", "optimistic", "proud", "confident", "success", "victory", "win", "winning"] {
        m.insert(word, 0.8);
    }
    
    // Very positive
    for word in ["perfect", "brilliant", "incredible", "outstanding", "spectacular", "magnificent", "glorious"] {
        m.insert(word, 1.0);
    }
    
    // Negative words
    for word in ["bad", "terrible", "awful", "horrible", "disgusting", "hate", "anger", "sad", "depressed", "lonely", "miserable", "worried", "anxious", "nervous", "scared", "fear", "pain", "hurt", "suffer", "fail", "loss", "lose", "defeat"] {
        m.insert(word, -0.8);
    }
    
    // Very negative
    for word in ["horrendous", "catastrophic", "devastating", "disastrous", "atrocious", "abysmal"] {
        m.insert(word, -1.0);
    }
    
    m
});

pub struct SentimentAnalyzer;

impl SentimentAnalyzer {
    pub fn new() -> Self {
        Self
    }
    
    pub fn analyze(&self, text: &str) -> Sentiment {
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut score = 0.0;
        let mut positive_count = 0;
        let mut negative_count = 0;
        
        for word in words {
            let lower = word.to_lowercase();
            let trimmed = lower.trim_matches(&[',', '.', '!', '?', ';', ':']);
            if let Some(&s) = SENTIMENT_WORDS.get(trimmed) {
                score += s;
                if s > 0.0 {
                    positive_count += 1;
                } else if s < 0.0 {
                    negative_count += 1;
                }
            }
        }
        
        if positive_count > 0 && negative_count > 0 {
            Sentiment::Mixed
        } else if score > 0.2 {
            Sentiment::Positive
        } else if score < -0.2 {
            Sentiment::Negative
        } else {
            Sentiment::Neutral
        }
    }
    
    pub fn analyze_word(&self, word: &str) -> f32 {
        let lower = word.to_lowercase();
        SENTIMENT_WORDS.get(lower.as_str()).copied().unwrap_or(0.0)
    }
}