// utils/mod.rs - Utility functions with apostrophe and contraction handling

mod log;
mod console;

use once_cell::sync::Lazy;
use std::collections::HashSet;

// Re-export log functionality
pub use log::ValidationLogger;

// Re-export console functionality
pub use console::Console;

static CONTRACTIONS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    HashSet::from([
        // Negative contractions
        "isn't", "aren't", "wasn't", "weren't",
        "don't", "doesn't", "didn't",
        "can't", "won't", "wouldn't", "couldn't", "shouldn't",
        "mightn't", "mustn't", "needn't", "daren't",
        // Pronoun + verb contractions
        "i'm", "you're", "he's", "she's", "it's", "we're", "they're",
        "i've", "you've", "we've", "they've",
        "i'll", "you'll", "he'll", "she'll", "it'll", "we'll", "they'll",
        "i'd", "you'd", "he'd", "she'd", "it'd", "we'd", "they'd",
        // Other common contractions
        "let's", "that's", "what's", "who's", "where's", "when's", "why's",
        "there's", "here's", "how's",
        "o'clock",
    ])
});

pub fn split_words(s: &str) -> Vec<String> {
    let mut result = Vec::new();
    
    for word in s.split_whitespace() {
        // First check for contractions
        let lower = word.to_lowercase();
        if is_contraction(&lower) {
            result.extend(expand_contraction(&lower));
            continue;
        }
        
        // Handle apostrophes (possessives, abbreviations)
        let mut current = String::new();
        let chars: Vec<char> = word.chars().collect();
        let mut i = 0;
        let len = chars.len();
        
        while i < len {
            let c = chars[i];
            
            if c == '\'' {
                // Push current word if any
                if !current.is_empty() {
                    result.push(current.clone());
                    current.clear();
                }
                // Add apostrophe as its own token
                result.push("'".to_string());
                i += 1;
                
                // Check for 's after apostrophe
                if i < len && (chars[i] == 's' || chars[i] == 'S') {
                    result.push("s".to_string());
                    i += 1;
                }
            } else if c.is_alphabetic() {
                current.push(c);
                i += 1;
            } else if c == '-' && !current.is_empty() {
                // Handle hyphenated words as single tokens
                current.push(c);
                i += 1;
            } else {
                // Strip other punctuation at ends only
                if !current.is_empty() {
                    // Check if this punctuation is at the end
                    let mut is_end_punctuation = true;
                    for j in i..len {
                        if chars[j].is_alphabetic() || chars[j] == '\'' {
                            is_end_punctuation = false;
                            break;
                        }
                    }
                    if is_end_punctuation {
                        result.push(current.clone());
                        current.clear();
                        break; // Skip trailing punctuation
                    } else {
                        current.push(c);
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
        }
        
        if !current.is_empty() {
            result.push(current);
        }
    }
    
    result
}

fn is_contraction(word: &str) -> bool {
    CONTRACTIONS.contains(word)
}

fn expand_contraction(contraction: &str) -> Vec<String> {
    match contraction {
        // Negative contractions (verb + not)
        "isn't" => vec!["is".to_string(), "not".to_string()],
        "aren't" => vec!["are".to_string(), "not".to_string()],
        "wasn't" => vec!["was".to_string(), "not".to_string()],
        "weren't" => vec!["were".to_string(), "not".to_string()],
        "don't" => vec!["do".to_string(), "not".to_string()],
        "doesn't" => vec!["does".to_string(), "not".to_string()],
        "didn't" => vec!["did".to_string(), "not".to_string()],
        "can't" => vec!["can".to_string(), "not".to_string()],
        "won't" => vec!["will".to_string(), "not".to_string()],
        "wouldn't" => vec!["would".to_string(), "not".to_string()],
        "couldn't" => vec!["could".to_string(), "not".to_string()],
        "shouldn't" => vec!["should".to_string(), "not".to_string()],
        "mightn't" => vec!["might".to_string(), "not".to_string()],
        "mustn't" => vec!["must".to_string(), "not".to_string()],
        "needn't" => vec!["need".to_string(), "not".to_string()],
        "daren't" => vec!["dare".to_string(), "not".to_string()],
        
        // Pronoun + be contractions
        "i'm" => vec!["i".to_string(), "am".to_string()],
        "you're" => vec!["you".to_string(), "are".to_string()],
        "he's" => vec!["he".to_string(), "is".to_string()],
        "she's" => vec!["she".to_string(), "is".to_string()],
        "it's" => vec!["it".to_string(), "is".to_string()],
        "we're" => vec!["we".to_string(), "are".to_string()],
        "they're" => vec!["they".to_string(), "are".to_string()],
        
        // Pronoun + have contractions
        "i've" => vec!["i".to_string(), "have".to_string()],
        "you've" => vec!["you".to_string(), "have".to_string()],
        "we've" => vec!["we".to_string(), "have".to_string()],
        "they've" => vec!["they".to_string(), "have".to_string()],
        
        // Pronoun + will contractions
        "i'll" => vec!["i".to_string(), "will".to_string()],
        "you'll" => vec!["you".to_string(), "will".to_string()],
        "he'll" => vec!["he".to_string(), "will".to_string()],
        "she'll" => vec!["she".to_string(), "will".to_string()],
        "it'll" => vec!["it".to_string(), "will".to_string()],
        "we'll" => vec!["we".to_string(), "will".to_string()],
        "they'll" => vec!["they".to_string(), "will".to_string()],
        
        // Pronoun + would/had contractions
        "i'd" => vec!["i".to_string(), "would".to_string()],
        "you'd" => vec!["you".to_string(), "would".to_string()],
        "he'd" => vec!["he".to_string(), "would".to_string()],
        "she'd" => vec!["she".to_string(), "would".to_string()],
        "it'd" => vec!["it".to_string(), "would".to_string()],
        "we'd" => vec!["we".to_string(), "would".to_string()],
        "they'd" => vec!["they".to_string(), "would".to_string()],
        
        // Other common contractions
        "let's" => vec!["let".to_string(), "us".to_string()],
        "that's" => vec!["that".to_string(), "is".to_string()],
        "what's" => vec!["what".to_string(), "is".to_string()],
        "who's" => vec!["who".to_string(), "is".to_string()],
        "where's" => vec!["where".to_string(), "is".to_string()],
        "when's" => vec!["when".to_string(), "is".to_string()],
        "why's" => vec!["why".to_string(), "is".to_string()],
        "there's" => vec!["there".to_string(), "is".to_string()],
        "here's" => vec!["here".to_string(), "is".to_string()],
        "how's" => vec!["how".to_string(), "is".to_string()],
        "o'clock" => vec!["of".to_string(), "the".to_string(), "clock".to_string()],
        
        _ => vec![contraction.to_string()],
    }
}

pub fn downcase_atom(s: &str) -> String {
    s.to_lowercase()
}

pub fn list_length<T>(list: &[T]) -> usize {
    list.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_possessive_handling() {
        assert_eq!(split_words("John's"), vec!["John", "'", "s"]);
        assert_eq!(split_words("cat's"), vec!["cat", "'", "s"]);
        assert_eq!(split_words("dogs'"), vec!["dogs", "'"]);
        assert_eq!(split_words("James'"), vec!["James", "'"]);
    }

    #[test]
    fn test_contraction_expansion() {
        assert_eq!(split_words("isn't"), vec!["is", "not"]);
        assert_eq!(split_words("I'm"), vec!["i", "am"]);
        assert_eq!(split_words("don't"), vec!["do", "not"]);
        assert_eq!(split_words("it's"), vec!["it", "is"]);
        assert_eq!(split_words("can't"), vec!["can", "not"]);
    }

    #[test]
    fn test_punctuation_stripping() {
        assert_eq!(split_words("Hello!"), vec!["Hello"]);
        assert_eq!(split_words("Hello, world!"), vec!["Hello", "world"]);
        assert_eq!(split_words("Is it?"), vec!["Is", "it"]);
    }

    #[test]
    fn test_complex_sentences() {
        assert_eq!(
            split_words("The dog isn't chasing John's cat!"),
            vec!["The", "dog", "is", "not", "chasing", "John", "'", "s", "cat"]
        );
        assert_eq!(
            split_words("I'm chasing the cat's toy"),
            vec!["i", "am", "chasing", "the", "cat", "'", "s", "toy"]
        );
    }
}