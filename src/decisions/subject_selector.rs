// src/decisions/subject_selector.rs - Logic for selecting valid subjects

use crate::lexicon::{Lexicon, WordType};
use rand::Rng;

pub struct SubjectSelector<'a> {
    lexicon: &'a Lexicon,
}

impl<'a> SubjectSelector<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self { lexicon }
    }
    
    /// Select a valid subject word based on the required type
    pub fn select_subject(&self, word_type: &WordType, rng: &mut impl Rng) -> String {
        match word_type {
            WordType::PronounSubj => {
                let pronouns = vec!["I", "you", "he", "she", "it", "we", "they"];
                let idx = rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::PronounSg3 => {
                let pronouns = vec!["he", "she", "it"];
                let idx = rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::NounSg => {
                let nouns = self.lexicon.list_words_by_type(&WordType::NounSg);
                if !nouns.is_empty() {
                    let idx = rng.gen_range(0..nouns.len());
                    nouns[idx].clone()
                } else {
                    "cat".to_string()
                }
            }
            WordType::NounPl => {
                let nouns = self.lexicon.list_words_by_type(&WordType::NounPl);
                if !nouns.is_empty() {
                    let idx = rng.gen_range(0..nouns.len());
                    nouns[idx].clone()
                } else {
                    "cats".to_string()
                }
            }
            WordType::Determiner => {
                let articles = vec!["the", "a", "an"];
                let idx = rng.gen_range(0..articles.len());
                articles[idx].to_string()
            }
            _ => {
                "cat".to_string()
            }
        }
    }
}