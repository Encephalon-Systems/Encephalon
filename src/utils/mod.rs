// utils/mod.rs - Utility functions

pub fn split_words(s: &str) -> Vec<String> {
    s.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()).to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

pub fn downcase_atom(s: &str) -> String {
    s.to_lowercase()
}

pub fn list_length<T>(list: &[T]) -> usize {
    list.len()
}