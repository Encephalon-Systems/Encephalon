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
    
    // Mildly positive
    for word in ["okay", "fine", "decent", "fair", "pleasant", "useful", "helpful", "friendly", "kind", "gentle", "warm", "bright", "clean", "fresh", "comfortable", "safe", "easy", "clear", "smooth", "healthy", "grateful", "thankful", "glad", "cheerful", "content"] {
        m.insert(word, 0.5);
    }

    // Positive words
    for word in ["good", "great", "excellent", "wonderful", "amazing", "awesome", "fantastic", "beautiful", "lovely", "nice", "happy", "joy", "love", "peace", "calm", "relaxed", "excited", "hopeful", "optimistic", "proud", "confident", "success", "victory", "win", "winning", "delighted", "pleased", "enjoy", "admire", "respect", "trust", "inspire", "celebrate", "thrive", "flourish", "reward", "achieve", "improve", "strong", "smart", "brave"] {
        m.insert(word, 0.8);
    }

    // Very positive
    for word in ["perfect", "brilliant", "incredible", "outstanding", "spectacular", "magnificent", "glorious", "phenomenal", "superb", "marvelous", "exceptional", "stunning", "flawless"] {
        m.insert(word, 1.0);
    }

    // Mildly negative
    for word in ["dull", "boring", "plain", "weak", "tired", "slow", "messy", "rough", "hard", "difficult", "confusing", "unclear", "annoying", "unfortunate", "clumsy", "awkward", "cold", "dirty", "cheap", "uncomfortable", "unsafe"] {
        m.insert(word, -0.5);
    }

    // Negative words
    for word in ["bad", "terrible", "awful", "horrible", "disgusting", "hate", "anger", "sad", "depressed", "lonely", "miserable", "worried", "anxious", "nervous", "scared", "fear", "pain", "hurt", "suffer", "fail", "loss", "lose", "defeat", "angry", "afraid", "cruel", "ugly", "broken", "wrong", "guilty", "ashamed", "jealous", "bitter", "gloomy", "weary", "stupid", "foolish", "rude", "selfish"] {
        m.insert(word, -0.8);
    }

    // Very negative
    for word in ["horrendous", "catastrophic", "devastating", "disastrous", "atrocious", "abysmal", "appalling", "dreadful", "horrific", "tragic", "deplorable", "monstrous"] {
        m.insert(word, -1.0);
    }

    // ── Lexicon top-up ───────────────────────────────────────────────────────

    // More mildly positive.
    for word in ["adequate", "reasonable", "tidy", "neat", "polite", "patient",
        "loyal", "honest", "sincere", "humble", "modest", "generous", "cozy",
        "snug", "lively", "vibrant", "promising", "favorable", "agreeable",
        "welcome", "refreshing", "soothing", "tender", "graceful"] {
        m.insert(word, 0.5);
    }

    // More positive.
    for word in ["delightful", "charming", "elegant", "splendid",
        "courageous", "thoughtful", "loving", "caring", "devoted", "triumphant",
        "victorious", "prosperous", "thriving", "blissful", "radiant", "uplifting",
        "heartening", "rewarding", "enchanting", "remarkable", "admirable",
        "praiseworthy"] {
        m.insert(word, 0.8);
    }

    // More very positive.
    for word in ["sublime", "transcendent", "peerless", "unrivaled", "matchless",
        "impeccable", "exquisite", "majestic", "heavenly", "miraculous"] {
        m.insert(word, 1.0);
    }

    // More mildly negative.
    for word in ["mediocre", "bland", "stale", "drab", "shabby", "flimsy",
        "sloppy", "tedious", "monotonous", "forgettable", "underwhelming",
        "inconvenient", "tiresome", "irksome", "petty", "stubborn", "gloomy",
        "uneasy", "restless", "sour", "bleak"] {
        m.insert(word, -0.5);
    }

    // More negative.
    for word in ["dreary", "hostile", "vicious", "spiteful", "malicious",
        "wretched", "pathetic", "useless", "worthless", "hopeless", "helpless",
        "frightening", "alarming", "distressing", "heartbreaking", "shameful",
        "disgraceful", "repulsive", "revolting", "sickening", "vile", "wicked",
        "corrupt", "greedy", "arrogant", "obnoxious"] {
        m.insert(word, -0.8);
    }

    // Bodily states — "My legs are really sore." drew no sympathy because
    // none of these was listed.
    for word in ["sore", "aching", "achy", "sick", "ill", "exhausted", "injured",
        "sprained", "swollen", "itchy", "dizzy", "feverish", "nauseous", "stiff"] {
        m.insert(word, -0.8);
    }

    // More very negative.
    for word in ["abhorrent", "loathsome", "despicable", "heinous", "gruesome",
        "ghastly", "nightmarish", "calamitous", "ruinous", "cataclysmic",
        "hellish", "agonizing"] {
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