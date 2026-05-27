// lexicon/numbers/cardinal.rs - Cardinal numbers with value parsing

use super::super::{Lexicon, WordType};

const BASIC_NUMBERS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
    "seventeen", "eighteen", "nineteen", "twenty", "thirty", "forty", "fifty",
    "sixty", "seventy", "eighty", "ninety",
];

const SCALE_NUMBERS: &[&str] = &[
    "hundred", "thousand", "million", "billion", "trillion",
];

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Number);
        lexicon.add_word(w, WordType::Adjective);
        lexicon.add_word(w, WordType::NounSg);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Basic numbers
    count += add(lexicon, BASIC_NUMBERS);
    
    // Scale numbers
    count += add(lexicon, SCALE_NUMBERS);
    
    // Compound numbers (twenty-one through ninety-nine)
    let tens_words = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let ones_words = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    
    let mut compounds = Vec::new();
    for tens in tens_words {
        for ones in ones_words {
            compounds.push(format!("{}-{}", tens, ones));
        }
    }
    
    let compound_refs: Vec<&str> = compounds.iter().map(|s| s.as_str()).collect();
    count += add(lexicon, &compound_refs);
    
    count
}

pub fn is_number(word: &str) -> bool {
    let word_lower = word.to_lowercase();
    
    BASIC_NUMBERS.contains(&word_lower.as_str()) ||
    SCALE_NUMBERS.contains(&word_lower.as_str()) ||
    (word_lower.contains('-') && word_lower.split('-').count() == 2)
}

/// Parse a number word and return its numeric value
pub fn parse_number_value(word: &str) -> Option<u64> {
    let word_lower = word.to_lowercase();
    
    // Basic numbers
    match word_lower.as_str() {
        "zero" => Some(0), "one" => Some(1), "two" => Some(2),
        "three" => Some(3), "four" => Some(4), "five" => Some(5),
        "six" => Some(6), "seven" => Some(7), "eight" => Some(8),
        "nine" => Some(9), "ten" => Some(10), "eleven" => Some(11),
        "twelve" => Some(12), "thirteen" => Some(13), "fourteen" => Some(14),
        "fifteen" => Some(15), "sixteen" => Some(16), "seventeen" => Some(17),
        "eighteen" => Some(18), "nineteen" => Some(19), "twenty" => Some(20),
        "thirty" => Some(30), "forty" => Some(40), "fifty" => Some(50),
        "sixty" => Some(60), "seventy" => Some(70), "eighty" => Some(80),
        "ninety" => Some(90), "hundred" => Some(100), "thousand" => Some(1000),
        "million" => Some(1_000_000), "billion" => Some(1_000_000_000),
        "trillion" => Some(1_000_000_000_000),
        _ => {
            // Handle hyphenated numbers like "twenty-one"
            if word_lower.contains('-') {
                let parts: Vec<&str> = word_lower.split('-').collect();
                if parts.len() == 2 {
                    if let (Some(tens), Some(ones)) = (parse_number_value(parts[0]), parse_number_value(parts[1])) {
                        return Some(tens + ones);
                    }
                }
            }
            None
        }
    }
}

/// Check if a number word represents a plural quantity (> 1)
pub fn is_plural_number(word: &str) -> bool {
    parse_number_value(word).map(|v| v > 1).unwrap_or(false)
}

/// Check if a number word represents a singular quantity (1)
pub fn is_singular_number(word: &str) -> bool {
    parse_number_value(word).map(|v| v == 1).unwrap_or(false)
}

/// Check if a number word represents zero
pub fn is_zero_number(word: &str) -> bool {
    parse_number_value(word).map(|v| v == 0).unwrap_or(false)
}