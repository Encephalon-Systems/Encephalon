// lexicon/mod.rs - Lexicon module with dynamic verb handling and multiple types per word

mod common;
mod core;
mod multi_def_speech;
mod nouns;
mod verbs;
mod adverbs;

pub use common::load_common;
pub use core::load_core;
pub use multi_def_speech::{disambiguate, is_multi_def, load_multi_def_words};
pub use nouns::detect_noun_form;
pub use nouns::load_nouns;
pub use verbs::get_base_verbs_for_debug;
pub use verbs::load_verbs;
pub use verbs::tag_verb_dynamically;

use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;

static WORD_TYPE_CACHE: Lazy<Mutex<HashMap<String, WordType>>> = Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WordType {
    Determiner,
    QuestionWord,
    NounSg,
    NounPl,
    VerbSg,
    VerbPl,
    VerbBase,
    VerbPast,
    VerbIng,
    VerbBe,      // is, am, was — singular be forms (NOT are/were)
    PronounSubj, // I, you, we, they — can be subjects
    PronounObj,  // me, us, them, him, her — objects only
    PronounSg3,  // he, she, it — third person singular
    Auxiliary,
    Adjective,
    Preposition,
    Adverb,
    Conjunction,
    Apostrophe,  // ' (possessive marker)
    Unknown,
}

/// A slot in a pattern — required or optional.
#[derive(Debug, Clone)]
pub struct Slot {
    pub word_type: WordType,
    pub optional: bool,
}

impl Slot {
    pub fn req(t: WordType) -> Self {
        Slot { word_type: t, optional: false }
    }
    pub fn opt(t: WordType) -> Self {
        Slot { word_type: t, optional: true }
    }
}

#[derive(Debug, Clone)]
pub struct Pattern {
    pub name: String,
    pub slots: Vec<Slot>,
    pub types: Vec<WordType>,
    pub priority: u8,  // Higher priority patterns match first
}

impl Pattern {
    pub fn new(name: &str, slots: Vec<Slot>) -> Self {
        let types: Vec<WordType> = slots.iter()
            .filter(|s| !s.optional)
            .map(|s| s.word_type.clone())
            .collect();
        Pattern {
            name: name.to_string(),
            slots,
            types,
            priority: 1,  // Default priority
        }
    }
    
    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority;
        self
    }
}

pub struct Lexicon {
    pub words: HashMap<String, Vec<WordType>>,  // Multiple types per word
    pub patterns: Vec<Pattern>,
}

impl Lexicon {
    pub fn new() -> Self {
        Lexicon { words: HashMap::new(), patterns: Vec::new() }
    }

    pub fn load_all(&mut self) {
        load_common(self);
        load_core(self);
        load_verbs(self);
        load_nouns(self);
        // Must be last: multi_def entries set default types that should
        // take precedence over any earlier ambiguous assignments.
        load_multi_def_words(self);
        println!("✓ Lexicon loaded");
    }

    pub fn add_word(&mut self, text: &str, word_type: WordType) {
        self.words
            .entry(text.to_string())
            .or_insert_with(Vec::new)
            .push(word_type);
        
        // Clear cache for this word
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.remove(text);
        }
    }
    
    /// Add multiple types for a word at once
    pub fn add_word_types(&mut self, text: &str, types: Vec<WordType>) {
        self.words
            .entry(text.to_string())
            .or_insert_with(Vec::new)
            .extend(types);
        
        // Clear cache for this word
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.remove(text);
        }
    }

    pub fn get_types(&self, word: &str) -> Option<&Vec<WordType>> {
        self.words.get(word)
    }
    
    /// Get the primary (first) type for a word
    pub fn get_primary_type(&self, word: &str) -> Option<WordType> {
        self.words.get(word).and_then(|types| types.first().cloned())
    }
    
    /// Check if a word has a specific type
    pub fn has_type(&self, word: &str, word_type: &WordType) -> bool {
        self.words
            .get(word)
            .map(|types| types.contains(word_type))
            .unwrap_or(false)
    }

    /// Context-free dynamic lookup with caching
    pub fn get_type_dynamic(&self, word: &str) -> WordType {
        // Check cache first
        if let Ok(cache) = WORD_TYPE_CACHE.lock() {
            if let Some(word_type) = cache.get(word) {
                return word_type.clone();
            }
        }
        
        let result = if let Some(types) = self.get_types(word) {
            // Return the first type if available
            types.first().cloned().unwrap_or(WordType::Unknown)
        } else if let Some(noun_type) = detect_noun_form(self, word) {
            noun_type
        } else if let Some(verb_type) = tag_verb_dynamically(self, word) {
            verb_type
        } else {
            WordType::Unknown
        };
        
        // Cache the result
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.insert(word.to_string(), result.clone());
        }
        
        result
    }

    /// Context-aware lookup with caching - returns the best type based on context
    pub fn get_type_with_context(
        &self,
        word: &str,
        prev_word: Option<&str>,
        next_word: Option<&str>,
    ) -> WordType {
        // Check context-sensitive cache key
        let cache_key = if prev_word.is_some() || next_word.is_some() {
            format!("{}|{:?}|{:?}", word, prev_word, next_word)
        } else {
            word.to_string()
        };
        
        if let Ok(cache) = WORD_TYPE_CACHE.lock() {
            if let Some(word_type) = cache.get(&cache_key) {
                return word_type.clone();
            }
        }
        
        let result = if is_multi_def(word) {
            if let Some(t) = disambiguate(self, word, prev_word, next_word) {
                t
            } else {
                self.get_type_dynamic(word)
            }
        } else {
            self.get_type_dynamic(word)
        };
        
        // Cache the result
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.insert(cache_key, result.clone());
        }
        
        result
    }

    pub fn add_pattern_slots(&mut self, name: &str, slots: Vec<Slot>) {
        self.patterns.push(Pattern::new(name, slots));
    }

    pub fn add_pattern_with_priority(&mut self, name: &str, slots: Vec<Slot>, priority: u8) {
        self.patterns.push(Pattern::new(name, slots).with_priority(priority));
    }

    pub fn add_pattern(&mut self, name: &str, types: Vec<WordType>) {
        let slots: Vec<Slot> = types.iter().map(|t| Slot::req(t.clone())).collect();
        self.patterns.push(Pattern::new(name, slots));
    }

    pub fn match_pattern(&self, words: &[String]) -> Vec<String> {
        let mut matches: Vec<(String, u8)> = self.patterns.iter()
            .filter(|p| self.match_slots(words, &p.slots))
            .map(|p| (p.name.clone(), p.priority))
            .collect();
        
        // Sort by priority (higher first)
        matches.sort_by(|a, b| b.1.cmp(&a.1));
        matches.into_iter().map(|(name, _)| name).collect()
    }

    fn match_slots(&self, words: &[String], slots: &[Slot]) -> bool {
        let mut wi = 0;
        let mut si = 0;

        while si < slots.len() && wi < words.len() {
            let prev = wi.checked_sub(1).map(|j| words[j].as_str());
            let next = words.get(wi + 1).map(|s| s.as_str());
            let actual = self.get_type_with_context(&words[wi], prev, next);

            // Subject position: reject objective pronouns
            if si == 0 && slots[si].word_type == WordType::PronounSubj {
                if actual == WordType::PronounObj {
                    return false;
                }
            }

            // Object position: reject subjective pronouns
            if slots[si].word_type == WordType::PronounObj && actual == WordType::PronounSubj {
                return false;
            }

            if actual == slots[si].word_type {
                wi += 1;
                si += 1;
            } else if slots[si].optional {
                si += 1;
            } else {
                return false;
            }
        }

        // Drain any remaining optional slots
        while si < slots.len() && slots[si].optional {
            si += 1;
        }

        wi == words.len() && si == slots.len()
    }

    pub fn diagnose(&self, words: &[String]) -> DiagResult {
        let tagged: Vec<WordType> = words.iter()
            .map(|w| self.get_type_dynamic(w))
            .collect();

        let unknown: Vec<String> = words.iter().zip(&tagged)
            .filter(|(_, t)| **t == WordType::Unknown)
            .map(|(w, _)| w.clone())
            .collect();

        let mut best_pattern: Option<String> = None;
        let mut best_score = 0usize;
        let mut best_fail: Option<FailDetail> = None;

        for pattern in &self.patterns {
            let (score, fail) = self.score_match(words, &tagged, &pattern.slots);
            // Adjust score by priority
            let adjusted_score = score + (pattern.priority as usize * 10);
            if adjusted_score > best_score {
                best_score = adjusted_score;
                best_pattern = Some(pattern.name.clone());
                best_fail = fail;
            }
        }

        DiagResult { unknown, best_pattern, best_fail }
    }

    fn score_match(
        &self,
        words: &[String],
        tagged: &[WordType],
        slots: &[Slot],
    ) -> (usize, Option<FailDetail>) {
        let mut wi = 0;
        let mut si = 0;
        let mut score = 0;

        while si < slots.len() && wi < words.len() {
            let actual = tagged[wi].clone();

            if actual == slots[si].word_type {
                score += 1;
                wi += 1;
                si += 1;
            } else if slots[si].optional {
                si += 1;
            } else {
                let fail = FailDetail {
                    word: words[wi].clone(),
                    actual: tagged[wi].clone(),
                    expected: slots[si].word_type.clone(),
                    position: wi,
                };
                return (score, Some(fail));
            }
        }
        (score, None)
    }

    pub fn suggest_corrections(&self, word: &str) -> Vec<String> {
        let mut suggestions = Vec::new();
        let target = word.to_lowercase();
        
        // Levenshtein distance search
        for (dict_word, _) in self.words.iter() {
            let distance = levenshtein_distance(&target, dict_word);
            if distance <= 2 && distance > 0 {
                suggestions.push(dict_word.clone());
                if suggestions.len() >= 5 {
                    break;
                }
            }
        }
        
        suggestions
    }

    pub fn list_words_by_type(&self, word_type: &WordType) -> Vec<String> {
        self.words.iter()
            .filter_map(|(w, types)| {
                if types.contains(word_type) {
                    Some(w.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    pub fn clear_cache(&self) {
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.clear();
        }
    }

    pub fn show_lexicon(&self) {
        println!("========================================");
        println!("LEXICON ({} unique words)", self.words.len());
        println!("========================================");
        for wt in [
            WordType::Determiner,
            WordType::QuestionWord,
            WordType::NounSg,
            WordType::NounPl,
            WordType::PronounSubj,
            WordType::PronounObj,
            WordType::PronounSg3,
            WordType::Auxiliary,
            WordType::VerbSg,
            WordType::VerbPl,
            WordType::VerbBe,
            WordType::VerbPast,
            WordType::VerbIng,
            WordType::Adjective,
            WordType::Preposition,
            WordType::Adverb,
            WordType::Conjunction,
            WordType::Apostrophe,
        ] {
            let words = self.list_words_by_type(&wt);
            if !words.is_empty() {
                print!("{:?} ({}): ", wt, words.len());
                if words.len() > 12 {
                    let mut sample = words.clone();
                    sample.sort();
                    println!("{:?} ...", &sample[..12]);
                } else {
                    let mut sorted = words;
                    sorted.sort();
                    println!("{:?}", sorted);
                }
            }
        }
        println!("========================================");
    }

    pub fn type_from_str(&self, s: &str) -> Option<WordType> {
        match s.to_lowercase().as_str() {
            "det" | "determiner"  => Some(WordType::Determiner),
            "qword" | "question" | "questionword" => Some(WordType::QuestionWord),
            "noun_sg" | "noun"    => Some(WordType::NounSg),
            "noun_pl"             => Some(WordType::NounPl),
            "verb_sg"             => Some(WordType::VerbSg),
            "verb_pl"             => Some(WordType::VerbPl),
            "verb_base"           => Some(WordType::VerbBase),
            "verb_past"           => Some(WordType::VerbPast),
            "verb_ing"            => Some(WordType::VerbIng),
            "verb_be"             => Some(WordType::VerbBe),
            "pronoun_subj"        => Some(WordType::PronounSubj),
            "pronoun_obj"         => Some(WordType::PronounObj),
            "pronoun_sg3"         => Some(WordType::PronounSg3),
            "aux" | "auxiliary"   => Some(WordType::Auxiliary),
            "adj" | "adjective"   => Some(WordType::Adjective),
            "prep" | "preposition" => Some(WordType::Preposition),
            "adv" | "adverb"      => Some(WordType::Adverb),
            "conj" | "conjunction" => Some(WordType::Conjunction),
            "'" | "apostrophe"    => Some(WordType::Apostrophe),
            _                     => None,
        }
    }

    pub fn debug_verb_detection(&self, word: &str) {
        println!("\n🔍 Debugging verb: '{}'", word);
        if let Some(types) = self.get_types(word) {
            println!("   ✓ Static dictionary: {:?}", types);
            return;
        }
        let base_verbs = get_base_verbs_for_debug(self);
        println!("   Base verbs: {}", base_verbs.len());
        if let Some(t) = tag_verb_dynamically(self, word) {
            println!("   ✓ Dynamic detection: {:?}", t);
        } else {
            println!("   ✗ Not detected as any verb form");
        }
    }
}

fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let len_a = a_chars.len();
    let len_b = b_chars.len();
    
    if len_a == 0 { return len_b; }
    if len_b == 0 { return len_a; }
    
    let mut matrix = vec![vec![0; len_b + 1]; len_a + 1];
    
    for i in 0..=len_a { matrix[i][0] = i; }
    for j in 0..=len_b { matrix[0][j] = j; }
    
    for i in 1..=len_a {
        for j in 1..=len_b {
            let cost = if a_chars[i-1] == b_chars[j-1] { 0 } else { 1 };
            matrix[i][j] = std::cmp::min(
                std::cmp::min(matrix[i-1][j] + 1, matrix[i][j-1] + 1),
                matrix[i-1][j-1] + cost
            );
        }
    }
    
    matrix[len_a][len_b]
}

#[derive(Debug)]
pub struct FailDetail {
    pub word: String,
    pub actual: WordType,
    pub expected: WordType,
    pub position: usize,
}

impl FailDetail {
    pub fn friendly_message(&self) -> String {
        match (&self.expected, &self.actual) {
            (WordType::PronounSubj, WordType::PronounObj) => 
                format!("'{}' is an object pronoun (me/him/her), use subject pronoun (I/he/she)", self.word),
            (WordType::PronounObj, WordType::PronounSubj) =>
                format!("'{}' is a subject pronoun (I/he/she), use object pronoun (me/him/her)", self.word),
            (WordType::VerbSg, WordType::VerbPl) =>
                format!("'{}' is plural form, but singular verb required (adds -s/-es)", self.word),
            (WordType::VerbPl, WordType::VerbSg) =>
                format!("'{}' is singular form, but plural verb required", self.word),
            (WordType::NounSg, WordType::NounPl) =>
                format!("'{}' is plural, but singular noun required", self.word),
            (WordType::NounPl, WordType::NounSg) =>
                format!("'{}' is singular, but plural noun required", self.word),
            _ => format!("Expected {:?} but got {:?}", self.expected, self.actual),
        }
    }
}

#[derive(Debug)]
pub struct DiagResult {
    pub unknown: Vec<String>,
    pub best_pattern: Option<String>,
    pub best_fail: Option<FailDetail>,
}