// lexicon/adjectives/emotion.rs - Emotional state adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Positive emotions
    count += add(lexicon, &[
        "happy", "grumpy", "joyful", "cheerful", "delighted", "pleased", "glad", "lucky",
        "ecstatic", "elated", "thrilled", "excited", "enthusiastic", "eager", "overeager",
        "content", "satisfied", "fulfilled", "grateful", "thankful",
        "peaceful", "calm", "relaxed", "serene", "tranquil", "composed",
        "hopeful", "optimistic", "encouraged", "inspired", "motivated",
        "proud", "accomplished", "successful", "confident", "assured",
        "loved", "cherished", "appreciated", "valued", "respected",
        "amused", "entertained", "interested", "curious", "intrigued",
    ]);
    
    // Negative emotions
    count += add(lexicon, &[
        "sad", "unhappy", "depressed", "gloomy", "grim", "miserable", "heartbroken", "disconsolate",
        "angry", "mad", "furious", "enraged", "irate", "annoyed",
        "frustrated", "irritated", "aggravated", "exasperated",
        "anxious", "nervous", "worried", "concerned", "uneasy", "tense",
        "scared", "afraid", "terrified", "frightened", "panicked",
        "lonely", "isolated", "abandoned", "neglected", "forgotten",
        "guilty", "ashamed", "embarrassed", "remorseful", "apologetic",
        "jealous", "envious", "resentful", "bitter", "spiteful",
        "disappointed", "let down", "dissatisfied", "unfulfilled",
        "bored", "tired", "exhausted", "fatigued", "weary", "drained",
        "confused", "perplexed", "baffled", "bewildered", "lost",
    ]);
    
    // Subtle emotions
    count += add(lexicon, &[
        "melancholy", "nostalgic", "wistful", "longing", "yearning",
        "contented", "placid", "serene", "tranquil", "unperturbed",
    ]);
    
    // Intense emotions
    count += add(lexicon, &[
        "furious", "livid", "incensed", "outraged", "indignant",
        "ecstatic", "euphoric", "blissful", "rapturous", "exultant",
        "despondent", "forlorn", "dejected", "crestfallen", "disheartened", "downcast",
        "astonished", "puzzled", "bewildered", "baffled", "perplexed", "dismayed",
        "thrilled", "elated", "overjoyed", "petrified", "distraught", "flustered",
    ]);
    
    // Social emotions
    count += add(lexicon, &[
        "embarrassed", "mortified", "humbled", "honored", "flattered",
        "resentful", "contemptuous", "scornful", "dismissive", "patronizing",
    ]);
    
    // Anxious spectrum
    count += add(lexicon, &[
        "apprehensive", "uneasy", "disquieted", "perturbed", "agitated",
        "distressed", "anguished", "tormented", "agonized", "devastated",
    ]);
    
    // Intensity modifiers
    count += add(lexicon, &[
        "slightly", "mildly", "moderately", "very", "extremely",
        "incredibly", "unbelievably", "absolutely", "completely",
        "utterly", "totally", "somewhat", "quite", "rather", "pretty",
    ]);
    
    count
}