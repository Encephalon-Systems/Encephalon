// lexicon/numbers/ordinal.rs - Ordinal numbers

use super::super::{Lexicon, WordType};

const ORDINAL_NUMBERS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh",
    "eighth", "ninth", "tenth", "eleventh", "twelfth", "thirteenth",
    "fourteenth", "fifteenth", "sixteenth", "seventeenth", "eighteenth",
    "nineteenth", "twentieth", "thirtieth", "fortieth", "fiftieth",
    "sixtieth", "seventieth", "eightieth", "ninetieth", "hundredth",
    "thousandth", "millionth", "billionth",
];

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Ordinal);
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Standard ordinals
    count += add(lexicon, ORDINAL_NUMBERS);
    
    // Compound ordinals (twenty-first, thirty-second, etc.)
    let tens_words = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let ordinal_suffixes = [
        ("one", "first"), ("two", "second"), ("three", "third"), ("four", "fourth"),
        ("five", "fifth"), ("six", "sixth"), ("seven", "seventh"), ("eight", "eighth"),
        ("nine", "ninth"),
    ];
    
    let mut compounds = Vec::new();
    for tens in tens_words {
        for (_ones, ordinal) in ordinal_suffixes {
            compounds.push(format!("{}-{}", tens, ordinal));
        }
    }
    
    let compound_refs: Vec<&str> = compounds.iter().map(|s| s.as_str()).collect();
    count += add(lexicon, &compound_refs);
    
    count
}

pub fn cardinal_to_ordinal(cardinal: &str) -> Option<String> {
    match cardinal.to_lowercase().as_str() {
        "one" => Some("first".to_string()),
        "two" => Some("second".to_string()),
        "three" => Some("third".to_string()),
        "four" => Some("fourth".to_string()),
        "five" => Some("fifth".to_string()),
        "six" => Some("sixth".to_string()),
        "seven" => Some("seventh".to_string()),
        "eight" => Some("eighth".to_string()),
        "nine" => Some("ninth".to_string()),
        "ten" => Some("tenth".to_string()),
        "eleven" => Some("eleventh".to_string()),
        "twelve" => Some("twelfth".to_string()),
        _ => {
            if cardinal.ends_with('y') {
                Some(format!("{}ieth", &cardinal[..cardinal.len() - 1]))
            } else {
                Some(format!("{}th", cardinal))
            }
        }
    }
}