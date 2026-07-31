// lexicon/prepositions/temporal.rs - Time-related prepositions

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Preposition);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Point in time
    count += add(lexicon, &[
        "after", "at", "before", "by", "during", "for", "in", "on", "past",
        "since", "through", "throughout", "till", "until", "up to", "upon",
    ]);
    
    // Duration
    count += add(lexicon, &[
        "across", "around", "for", "in", "over", "through", "throughout",
    ]);
    
    // Relative time
    count += add(lexicon, &[
        "after", "before", "following", "preceding", "prior to", "subsequent to",
    ]);
    
    // Additional temporal prepositions
    count += add(lexicon, &[
        "about", "against", "ahead of", "an", "ante", "around", "as of",
        "behind", "below", "beneath", "beside", "bet", "circa", "ere",
        "hence", "henceforth", "in between", "in the course of",
        "in the midst of", "mid", "midst", "next", "nigh", "of", "off",
        "on", "onto", "opposite", "out", "out of", "outside", "pending",
        "plus", "post", "pre", "prior to", "pro", "qua", "re", "subsequent to",
        "than", "thru", "to", "toward", "towards", "unto", "up", "up until",
        "while", "whilst", "with",
    ]);
    
    count
}