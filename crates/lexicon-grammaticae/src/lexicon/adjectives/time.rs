// lexicon/adjectives/time.rs - Time-related adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    count += add(lexicon, &[
        // Temporal qualities
        "early", "late", "prompt", "punctual", "tardy", "delayed", "overdue",
        "immediate", "instant", "rapid", "quick", "fast", "slow",
        "gradual", "sudden", "abrupt", "unexpected", "unforeseen",
        
        // Duration
        "long", "short", "brief", "lengthy", "extended", "prolonged",
        "endless", "eternal", "perpetual", "temporary", "permanent",
        "momentary", "fleeting", "ephemeral", "transient", "lasting",
        
        // Frequency
        "frequent", "regular", "constant", "continuous", "recurring",
        "periodic", "occasional", "sporadic", "intermittent", "rare",
        "infrequent", "daily", "weekly", "monthly", "yearly", "annual",
        "quarterly", "seasonal", "biannual", "biennial", "centennial",
        
        // Time periods
        "past", "present", "future", "current", "previous", "next",
        "upcoming", "forthcoming", "imminent", "impending", "looming",
        "recent", "ancient", "modern", "contemporary", "old-fashioned",
        "dated", "outdated", "obsolete", "antique", "vintage",
        
        // Sequential
        "first", "second", "third", "last", "final", "initial", "primary",
        "secondary", "tertiary", "subsequent", "preceding", "following",
        "previous", "next", "former", "latter", "ultimate", "penultimate",
        
        // New time-related
        "concurrent", "simultaneous", "coincident", "synchronous", "parallel",
        "asynchronous", "sequential", "serial", "consecutive", "successive",
        "intermittent", "sporadic", "fitful", "irregular", "erratic",
        
        // Recency/Future
        "imminent", "forthcoming", "upcoming", "approaching", "impending",
        "recent", "fresh", "newly-minted", "hot-off-the-press", "latest",
        
        // Duration-based
        "protracted", "prolonged", "long-drawn-out", "extended", "lengthy",
        "truncated", "abbreviated", "shortened", "curtailed", "condensed",
        
        // Age descriptors
        "timeless", "ageless", "evergreen", "perennial", "eternal",
        "ephemeral", "momentary", "fleeting", "transient", "evanescent",
    ]);
    
    count
}