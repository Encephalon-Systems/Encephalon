// src/decisions/determiner_selector.rs - Logic for selecting determiners

use rand::Rng;

pub struct DeterminerSelector;

impl DeterminerSelector {
    pub fn new() -> Self {
        Self
    }
    
    /// Select a determiner for subject position (only articles, no possessives)
    /// This prevents sentences like "My cat sleeps" from having "My" as the subject
    /// when used as a determiner without a following noun.
    pub fn select_subject_determiner(&self, rng: &mut impl Rng) -> String {
        let articles = vec!["the", "a", "an"];
        let idx = rng.gen_range(0..articles.len());
        articles[idx].to_string()
    }
    
    /// Select any determiner (including possessives) for non-subject positions
    /// Possessives like "my", "your", "his", "her", "its", "our", "their" are allowed here
    /// because they modify nouns in object positions (e.g., "I see my cat")
    pub fn select_any_determiner(&self, rng: &mut impl Rng) -> String {
        let determiners = vec![
            "the", "a", "an",           // articles
            "my", "your", "his", "her", "its", "our", "their"  // possessives
        ];
        let idx = rng.gen_range(0..determiners.len());
        determiners[idx].to_string()
    }
    
    /// Select only articles (no possessives) - used for subject position when
    /// the determiner is part of a noun phrase that is the subject
    pub fn select_article(&self, rng: &mut impl Rng) -> String {
        let articles = vec!["the", "a", "an"];
        let idx = rng.gen_range(0..articles.len());
        // Handle 'an' vs 'a' - this will be checked by the word generator
        articles[idx].to_string()
    }
}