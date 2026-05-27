// lexicon/adverbs/frequency.rs - Frequency adverbs (how often)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Basic frequency adverbs
    count += add(lexicon, &[
        "often", "always", "never", "sometimes", "usually", "normally",
        "frequently", "rarely", "occasionally", "constantly", "continuously",
        "daily", "weekly", "monthly", "yearly", "regularly", "irregularly",
        "seldom", "ever", "repeatedly", "habitually", "periodically",
        "sporadically", "intermittently", "systematically", "routinely",
    ]);
    
    // High frequency (100%)
    count += add(lexicon, &[
        "always", "constantly", "continually", "continuously", "incessantly",
        "perpetually", "eternally", "endlessly", "unfailingly", "invariably",
        "uniformly", "consistently", "persistently", "relentlessly",
        "unremittingly", "ceaselessly", "interminably", "permanently",
        "everlastingly", "unendingly", "unceasingly", "uninterruptedly",
    ]);
    
    // High frequency (80-99%)
    count += add(lexicon, &[
        "usually", "normally", "generally", "typically", "commonly",
        "ordinarily", "customarily", "habitually", "traditionally",
        "conventionally", "regularly", "routinely", "standardly",
    ]);
    
    // Medium-high frequency (60-80%)
    count += add(lexicon, &[
        "often", "frequently", "repeatedly", "regularly", "systematically",
        "methodically", "consistently", "persistently", "continually",
    ]);
    
    // Medium frequency (40-60%)
    count += add(lexicon, &[
        "sometimes", "occasionally", "periodically", "cyclically", "seasonally",
        "episodically", "sporadically", "intermittently", "recurrently",
        "iteratively", "repetitively", "sequentially", "alternately",
    ]);
    
    // Low frequency (20-40%)
    count += add(lexicon, &[
        "infrequently", "rarely", "seldom", "sporadically", "irregularly",
        "randomly", "erratically", "haphazardly", "unpredictably",
        "uncommonly", "unusually", "exceptionally", "occasionally",
    ]);
    
    // Very low frequency (0-20%)
    count += add(lexicon, &[
        "hardly", "scarcely", "barely", "almost never", "practically never",
        "virtually never", "rarely ever", "seldom ever", "never",
    ]);
    
    // Definite frequency (specific counts)
    count += add(lexicon, &[
        "once", "twice", "thrice", "once weekly", "twice monthly",
        "three times", "four times", "multiple times", "numerous times",
        "countless times", "innumerable times", "several times",
    ]);
    
    // Indefinite frequency
    count += add(lexicon, &[
        "frequently", "repeatedly", "many times", "numerous times",
        "countless times", "innumerable times", "innumerably",
        "copiously", "abundantly", "plentifully", "profusely",
    ]);
    
    count
}