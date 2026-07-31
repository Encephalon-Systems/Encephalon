// src/decisions/determiner_selector.rs - Logic for selecting determiners

use rand::Rng;

pub struct DeterminerSelector;

impl DeterminerSelector {
    pub fn new() -> Self {
        Self
    }
    
    /// Select a determiner for subject position (only articles, no possessives)
    pub fn select_subject_determiner(&self, rng: &mut impl Rng) -> String {
        let articles = vec!["the", "a", "an"];
        let idx = rng.gen_range(0..articles.len());
        articles[idx].to_string()
    }
    
    /// Select any determiner (including possessives)
    pub fn select_any_determiner(&self, rng: &mut impl Rng) -> String {
        let determiners = vec![
            "the", "a", "an",
            "my", "your", "his", "her", "its", "our", "their"
        ];
        let idx = rng.gen_range(0..determiners.len());
        determiners[idx].to_string()
    }
    
    /// Select only articles (no possessives) - used for subject position
    pub fn select_article(&self, rng: &mut impl Rng) -> String {
        let articles = vec!["the", "a", "an"];
        let idx = rng.gen_range(0..articles.len());
        articles[idx].to_string()
    }
    
    /// NEW: Select article based on following word's initial sound
    pub fn select_article_for_word(&self, next_word: Option<&str>, rng: &mut impl Rng) -> String {
        if let Some(word) = next_word {
            if self.starts_with_vowel_sound(word) {
                return "an".to_string();
            }
        }
        // Default to "a" for consonant sounds, sometimes "the"
        let options = vec!["a", "the"];
        let idx = rng.gen_range(0..options.len());
        options[idx].to_string()
    }
    
    /// Check if a word starts with a vowel sound (for "an" rule).
    ///
    /// Delegates to the one canonical copy in `utils`. This used to be a third
    /// hand-maintained duplicate that had drifted from the validator's — it
    /// answered "a herb" where the validator answered "an herb".
    fn starts_with_vowel_sound(&self, word: &str) -> bool {
        crate::utils::starts_with_vowel_sound(word)
    }
}