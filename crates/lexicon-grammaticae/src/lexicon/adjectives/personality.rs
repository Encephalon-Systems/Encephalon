// lexicon/adjectives/personality.rs - Personality trait adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Positive traits
    count += add(lexicon, &[
        "kind", "friendly", "nice", "polite", "courteous", "respectful",
        "helpful", "generous", "charitable", "compassionate", "empathetic",
        "understanding", "patient", "tolerant", "accepting", "open-minded",
        "honest", "truthful", "sincere", "genuine", "authentic",
        "loyal", "faithful", "devoted", "dedicated", "committed",
        "brave", "courageous", "fearless", "bold", "confident",
        "humble", "modest", "unassuming", "down-to-earth",
        "intelligent", "smart", "brilliant", "clever", "wise",
        "creative", "imaginative", "innovative", "artistic",
        "funny", "humorous", "witty", "amusing", "entertaining",
        // "Rowing is fun." `fun` was absent from the lexicon entirely (found
        // when the engine rejected Lingua's replies).
        "fun",
        "optimistic", "positive", "hopeful", "cheerful", "joyful",
        "reliable", "dependable", "trustworthy", "responsible",
        "ambitious", "driven", "motivated", "determined", "persistent",
        "organized", "neat", "tidy", "methodical", "systematic",
        "fierce", "cautious", "diligent", "stubborn", "vain", "timid",
        "reckless", "arrogant", "selfish", "ruthless", "gentle", "assertive",
    ]);
    
    // Neutral traits
    count += add(lexicon, &[
        "quiet", "shy", "introverted", "extroverted", "reserved",
        "outgoing", "social", "aloof", "distant", "cool", "calm",
        "serious", "solemn", "thoughtful", "pensive", "reflective",
        "practical", "realistic", "idealistic", "romantic", "dreamy",
        "logical", "rational", "reasonable", "sensible", "pragmatic",
        "spiritual", "religious", "secular", "worldly", "naive",
    ]);
    
    // Negative traits
    count += add(lexicon, &[
        "mean", "cruel", "nasty", "vicious", "malicious", "spiteful",
        "rude", "impolite", "disrespectful", "insulting", "offensive",
        "selfish", "greedy", "self-centered", "egotistical", "arrogant",
        "lazy", "idle", "indolent", "slothful", "unmotivated",
        "dishonest", "deceitful", "dishonorable", "untrustworthy", "sneaky",
        "cowardly", "timid", "fearful", "anxious", "insecure",
        "pessimistic", "negative", "cynical", "hopeless", "depressed",
        "irresponsible", "unreliable", "careful", "careless", "negligent", "reckless", "remiss",
        "stubborn", "inflexible", "rigid", "unyielding", "obstinate",
        "jealous", "envious", "resentful", "bitter", "hostile",
    ]);
    
    // Intellectual traits
    count += add(lexicon, &[
        "analytical", "methodical", "systematic", "logical", "rational",
        "intuitive", "perceptive", "insightful", "astute", "shrewd",
        "inquisitive", "curious", "questioning", "probing", "in-depth",
    ]);
    
    // Social traits
    count += add(lexicon, &[
        "charismatic", "magnetic", "engaging", "captivating", "enchanting",
        "diplomatic", "tactful", "discreet", "prudent", "judicious",
        "gregarious", "sociable", "convivial", "affable", "genial",
        "aloof", "detached", "standoffish", "reserved", "withdrawn",
    ]);
    
    // Work ethic
    count += add(lexicon, &[
        "diligent", "assiduous", "sedulous", "industrious", "conscientious",
        "scrupulous", "meticulous", "painstaking", "thorough", "exacting",
        "lackadaisical", "perfunctory", "cursory", "negligent", "slipshod",
    ]);
    
    // Moral traits
    count += add(lexicon, &[
        "virtuous", "righteous", "upstanding", "honorable", "principled",
        "unscrupulous", "unprincipled", "dishonorable", "corrupt", "venal",
        "magnanimous", "benevolent", "altruistic", "selfless", "philanthropic",
    ]);
    
    count
}