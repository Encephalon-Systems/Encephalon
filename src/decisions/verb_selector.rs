// src/decisions/verb_selector.rs - Logic for selecting verbs with agreement

use crate::lexicon::{Lexicon, WordType};
use rand::Rng;

pub struct VerbSelector<'a> {
    lexicon: &'a Lexicon,
}

impl<'a> VerbSelector<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self { lexicon }
    }
    
    /// Select a be-verb that agrees with the subject
    pub fn select_be_verb(&self, subject: Option<&str>, rng: &mut impl Rng) -> String {
        if let Some(subj) = subject {
            let subj_lower = subj.to_lowercase();
            match subj_lower.as_str() {
                "i" => return "am".to_string(),
                "you" => return "are".to_string(),
                "he" | "she" | "it" => return "is".to_string(),
                "we" | "they" => return "are".to_string(),
                _ => {
                    if subj_lower.ends_with('s') && !subj_lower.ends_with("fish") {
                        return "are".to_string();
                    } else {
                        return "is".to_string();
                    }
                }
            }
        }
        let be_verbs = vec!["is", "are", "was", "were"];
        let idx = rng.gen_range(0..be_verbs.len());
        be_verbs[idx].to_string()
    }
    
    /// Select a past participle (for perfect tenses like "have eaten", "has gone")
    pub fn select_past_participle(&self, rng: &mut impl Rng) -> String {
        // Past participles are stored as VerbPast in the lexicon
        let participles = self.lexicon.list_words_by_type(&WordType::VerbPast);
        if !participles.is_empty() {
            let idx = rng.gen_range(0..participles.len());
            return participles[idx].clone();
        }
        // Fallback common past participles for when lexicon is empty
        let fallback = vec![
            "eaten", "drunk", "run", "walked", "talked", "slept", "played",
            "worked", "studied", "sung", "danced", "jumped", "sat", "stood",
            "laughed", "cried", "thought", "known", "seen", "heard", "felt",
            "loved", "hated", "written", "read", "driven", "flown", "broken",
            "chosen", "spoken", "taken", "given", "made", "said", "gone",
            "forgotten", "begun", "bought", "caught", "taught",
        ];
        let idx = rng.gen_range(0..fallback.len());
        fallback[idx].to_string()
    }
    
    /// Select a verb that agrees with the subject
    pub fn select_verb(&self, word_type: &WordType, subject: Option<&str>, rng: &mut impl Rng) -> String {
        match word_type {
            WordType::VerbBe => self.select_be_verb(subject, rng),
            WordType::VerbPast => {
                // For past participle slots (perfect tenses), return past participle
                self.select_past_participle(rng)
            }
            WordType::VerbSg => {
                if let Some(subj) = subject {
                    let subj_lower = subj.to_lowercase();
                    let is_singular = matches!(subj_lower.as_str(), "he" | "she" | "it") ||
                        (!subj_lower.ends_with('s') && subj_lower != "i" && subj_lower != "you" && subj_lower != "we" && subj_lower != "they");
                    
                    if !is_singular {
                        // Need plural verb instead
                        let plural_words = self.lexicon.list_words_by_type(&WordType::VerbPl);
                        if !plural_words.is_empty() {
                            let idx = rng.gen_range(0..plural_words.len());
                            return plural_words[idx].clone();
                        }
                    }
                }
                let verbs = self.lexicon.list_words_by_type(&WordType::VerbSg);
                if !verbs.is_empty() {
                    let idx = rng.gen_range(0..verbs.len());
                    verbs[idx].clone()
                } else {
                    "runs".to_string()
                }
            }
            WordType::VerbPl => {
                if let Some(subj) = subject {
                    let subj_lower = subj.to_lowercase();
                    let is_plural = matches!(subj_lower.as_str(), "i" | "you" | "we" | "they") ||
                        subj_lower.ends_with('s');
                    
                    if !is_plural {
                        // Need singular verb instead
                        let singular_words = self.lexicon.list_words_by_type(&WordType::VerbSg);
                        if !singular_words.is_empty() {
                            let idx = rng.gen_range(0..singular_words.len());
                            return singular_words[idx].clone();
                        }
                    }
                }
                let verbs = self.lexicon.list_words_by_type(&WordType::VerbPl);
                if !verbs.is_empty() {
                    let idx = rng.gen_range(0..verbs.len());
                    verbs[idx].clone()
                } else {
                    "run".to_string()
                }
            }
            _ => {
                let words = self.lexicon.list_words_by_type(word_type);
                if !words.is_empty() {
                    let idx = rng.gen_range(0..words.len());
                    words[idx].clone()
                } else {
                    "run".to_string()
                }
            }
        }
    }
}