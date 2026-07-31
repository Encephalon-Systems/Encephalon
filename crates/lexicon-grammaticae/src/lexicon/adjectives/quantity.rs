// lexicon/adjectives/quantity.rs - Quantity/amount adjectives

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
        // Basic quantity
        "many", "much", "more", "most", "less", "least", "few", "fewer",
        "several", "numerous", "countless", "innumerable", "multiple",
        "single", "double", "triple", "quadruple", "multiple",
        
        // Definite numbers
        "one", "two", "three", "four", "five", "six", "seven", "eight",
        "nine", "ten", "eleven", "twelve", "thirteen", "fourteen",
        "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy",
        "eighty", "ninety", "hundred", "thousand", "million", "billion",
        
        // Indefinite quantity
        "some", "any", "no", "none", "all", "every", "each", "both",
        "either", "neither", "various", "diverse", "assorted", "mixed",
        
        // Proportional quantity
        "whole", "entire", "complete", "total", "partial", "half",
        "quarter", "third", "fourth", "fifth", "tenth", "hundredth",
        
        // Relative quantity
        "abundant", "plentiful", "scarce", "rare", "sparse", "dense",
        "concentrated", "diluted", "enough", "sufficient", "adequate",
        "insufficient", "inadequate", "lacking", "missing",
    ]);
    
    count
}