// lexicon/numbers/fractional.rs - Fractional numbers

use super::super::{Lexicon, WordType};

const FRACTIONS: &[(&str, &str)] = &[
    ("half", "halves"), ("quarter", "quarters"), ("third", "thirds"),
    ("fourth", "fourths"), ("fifth", "fifths"), ("sixth", "sixths"),
    ("seventh", "sevenths"), ("eighth", "eighths"), ("ninth", "ninths"),
    ("tenth", "tenths"),
];

const FRACTIONAL_EXPRESSIONS: &[&str] = &[
    "two-thirds", "three-quarters", "three-fourths", "four-fifths",
    "five-sixths", "six-sevenths", "seven-eighths", "eight-ninths", "nine-tenths",
];

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Number);
        lexicon.add_word(w, WordType::NounSg);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Singular fractions
    let singulars: Vec<&str> = FRACTIONS.iter().map(|(s, _)| *s).collect();
    count += add(lexicon, &singulars);
    
    // Plural fractions
    let plurals: Vec<&str> = FRACTIONS.iter().map(|(_, p)| *p).collect();
    count += add(lexicon, &plurals);
    
    // Fractional expressions (already &'static str)
    count += add(lexicon, FRACTIONAL_EXPRESSIONS);
    
    count
}

pub fn is_fraction(word: &str) -> bool {
    let word_lower = word.to_lowercase();
    
    // Check singular fractions
    for (singular, _) in FRACTIONS {
        if word_lower == *singular {
            return true;
        }
    }
    
    // Check plural fractions
    for (_, plural) in FRACTIONS {
        if word_lower == *plural {
            return true;
        }
    }
    
    // Check fractional expressions
    for expr in FRACTIONAL_EXPRESSIONS {
        if word_lower == *expr {
            return true;
        }
    }
    
    false
}