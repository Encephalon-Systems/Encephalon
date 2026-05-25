// lexicon/multi_def_speech.rs - Words with multiple parts of speech
//
// Disambiguation strategy:
//   1. After a determiner/possessive/adjective → prefer noun
//   2. After a subject pronoun → prefer verb
//   3. Before a noun → prefer adjective
//   4. Before a verb → prefer pronoun subject or noun subject
//   5. After a preposition → prefer noun or object pronoun
//   6. After "to" → prefer verb base
//   7. Otherwise → use default (first in the types list)

use once_cell::sync::Lazy;
use super::{Lexicon, WordType};

pub struct MultiDefWord {
    pub word: &'static str,
    pub types: Vec<WordType>,
    pub default: WordType,
}

impl MultiDefWord {
    pub fn new(word: &'static str, types: Vec<WordType>) -> Self {
        let default = types[0].clone();
        MultiDefWord { word, types, default }
    }
}

pub static MULTI_DEF_WORDS: Lazy<Vec<MultiDefWord>> = Lazy::new(|| vec![
    // =====================================================
    // POSSESSIVE DETERMINERS / PRONOUNS
    // =====================================================
    MultiDefWord::new("my",      vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("your",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("his",     vec![WordType::Determiner, WordType::PronounSubj, WordType::PronounSg3]),
    MultiDefWord::new("her",     vec![WordType::Determiner, WordType::PronounObj, WordType::PronounSg3]),
    MultiDefWord::new("its",     vec![WordType::Determiner, WordType::PronounSg3]),
    MultiDefWord::new("our",     vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("their",   vec![WordType::Determiner, WordType::PronounSubj]),

    // =====================================================
    // NOUN / VERB pairs (most common ambiguity)
    // =====================================================
    MultiDefWord::new("run",     vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("walk",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("talk",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("sing",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("dance",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("fight",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("call",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("start",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("end",     vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("change",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("help",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("look",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("smile",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("sleep",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("dream",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("work",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("play",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("study",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("visit",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("review",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("record",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("present", vec![WordType::VerbPl, WordType::NounSg, WordType::Adjective]),
    MultiDefWord::new("object",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("subject", vec![WordType::NounSg, WordType::VerbPl, WordType::Adjective]),
    MultiDefWord::new("permit",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("conduct", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("produce", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("refuse",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("desert",  vec![WordType::NounSg, WordType::VerbPl]),

    // =====================================================
    // NOUN / ADJECTIVE pairs
    // =====================================================
    MultiDefWord::new("light",    vec![WordType::NounSg,   WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("dark",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("cold",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("hot",      vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("right",    vec![WordType::Adjective, WordType::NounSg, WordType::Adverb]),
    MultiDefWord::new("wrong",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("free",     vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("clean",    vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("dry",      vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("open",     vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("close",    vec![WordType::VerbPl,    WordType::Adjective]),
    MultiDefWord::new("empty",    vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("full",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("total",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("regular",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("medical",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("physical", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("mental",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("social",   vec![WordType::Adjective, WordType::NounSg]),

    // =====================================================
    // ADJECTIVE / ADVERB pairs
    // =====================================================
    MultiDefWord::new("fast",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("slow",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("hard",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("early",    vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("late",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("high",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("low",      vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("deep",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("wide",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("direct",   vec![WordType::Adjective, WordType::Adverb, WordType::VerbPl]),
    MultiDefWord::new("straight", vec![WordType::Adjective, WordType::Adverb]),

    // =====================================================
    // VERB / ADJECTIVE pairs (participles used as adjectives)
    // =====================================================
    MultiDefWord::new("tired",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("excited",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("bored",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("interested", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("surprised",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("confused",   vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("frustrated", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("satisfied",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("limited",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("marked",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("mixed",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("broken",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("written",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("spoken",     vec![WordType::Adjective, WordType::VerbPast]),

    // =====================================================
    // VERB / NOUN with -ing form (gerunds vs progressives)
    // =====================================================
    MultiDefWord::new("running",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("walking",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("swimming", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("reading",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("writing",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("painting", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("drawing",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("meeting",  vec![WordType::NounSg,  WordType::VerbIng]),
    MultiDefWord::new("building", vec![WordType::NounSg,  WordType::VerbIng]),

    // =====================================================
    // DETERMINER / PRONOUN (ambiguous without context)
    // =====================================================
    MultiDefWord::new("this",    vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("that",    vec![WordType::Determiner,  WordType::PronounSubj, WordType::Conjunction]),
    MultiDefWord::new("these",   vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("those",   vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("some",    vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("any",     vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("none",    vec![WordType::PronounSubj, WordType::Determiner]),
    MultiDefWord::new("all",     vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("both",    vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("each",    vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("either",  vec![WordType::Determiner,  WordType::PronounSubj]),
    MultiDefWord::new("neither", vec![WordType::Determiner,  WordType::PronounSubj]),

    // =====================================================
    // PREPOSITION / CONJUNCTION / ADVERB
    // =====================================================
    MultiDefWord::new("before",  vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("after",   vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("since",   vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("until",   vec![WordType::Preposition, WordType::Conjunction]),
    MultiDefWord::new("for",     vec![WordType::Preposition, WordType::Conjunction]),
    MultiDefWord::new("but",     vec![WordType::Conjunction, WordType::Preposition]),
    MultiDefWord::new("like",    vec![WordType::Preposition, WordType::Conjunction, WordType::VerbPl]),
    MultiDefWord::new("than",    vec![WordType::Conjunction, WordType::Preposition]),

    // =====================================================
    // MEDICAL DOMAIN SPECIFIC
    // =====================================================
    MultiDefWord::new("chronic",      vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("acute",        vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("severe",       vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("mild",         vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("positive",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("negative",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("diagnosis",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("treatment",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("recovery",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("prescription", vec![WordType::NounSg, WordType::VerbPl]),

    // =====================================================
    // FAMILIAL TERMS (can be names or relationships)
    // =====================================================
    MultiDefWord::new("mom",      vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("dad",      vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("mother",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("father",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("brother",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("sister",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("cousin",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("aunt",     vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("uncle",    vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("grandma",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("grandpa",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("parent",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("child",    vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("kid",      vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("spouse",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("husband",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("wife",     vec![WordType::NounSg, WordType::NounSg]),

    // =====================================================
    // COMMON SHORT WORDS (highly ambiguous)
    // =====================================================
    MultiDefWord::new("up",      vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("down",    vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("in",      vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("out",     vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective]),
    MultiDefWord::new("on",      vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("off",     vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective]),
    MultiDefWord::new("over",    vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("under",   vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("through", vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("around",  vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("still",   vec![WordType::Adverb,      WordType::Adjective,   WordType::VerbPl]),
    MultiDefWord::new("just",    vec![WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("only",    vec![WordType::Adverb,      WordType::Adjective,   WordType::Conjunction]),
    MultiDefWord::new("back",    vec![WordType::Adverb,      WordType::NounSg,      WordType::Adjective]),
]);

/// Load all multi-definition words into the lexicon using each word's default type.
/// Call this LAST in load_all() so it doesn't get overwritten by other loaders.
pub fn load_multi_def_words(lexicon: &mut Lexicon) {
    for entry in MULTI_DEF_WORDS.iter() {
        lexicon.add_word_types(entry.word, entry.types.clone());
    }
    println!("✓ Loaded {} multi-definition words", MULTI_DEF_WORDS.len());
}

/// Context-sensitive disambiguation for a word known to be multi-definition.
/// Returns the most likely WordType given the surrounding words.
pub fn disambiguate(
    lexicon: &Lexicon,
    word: &str,
    prev_word: Option<&str>,
    next_word: Option<&str>,
) -> Option<WordType> {
    let entry = MULTI_DEF_WORDS.iter().find(|e| e.word == word)?;

    // Rule 1: After a determiner → noun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Determiner)
            && entry.types.contains(&WordType::NounSg)
        {
            return Some(WordType::NounSg);
        }
    }

    // Rule 2: After a possessive → noun
    const POSSESSIVES: &[&str] = &["my", "your", "his", "her", "its", "our", "their"];
    if let Some(prev) = prev_word {
        if POSSESSIVES.contains(&prev) && entry.types.contains(&WordType::NounSg) {
            return Some(WordType::NounSg);
        }
    }

    // Rule 3: After an adjective → noun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Adjective)
            && entry.types.contains(&WordType::NounSg)
        {
            return Some(WordType::NounSg);
        }
    }

    // Rule 4: After a subject or Sg3 pronoun → verb
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::PronounSubj) || lexicon.has_type(prev, &WordType::PronounSg3) {
            if entry.types.contains(&WordType::VerbPl) {
                return Some(WordType::VerbPl);
            }
            if entry.types.contains(&WordType::VerbSg) {
                return Some(WordType::VerbSg);
            }
        }
    }

    // Rule 5: Before a singular noun → adjective
    if let Some(next) = next_word {
        if lexicon.has_type(next, &WordType::NounSg)
            && entry.types.contains(&WordType::Adjective)
        {
            return Some(WordType::Adjective);
        }
    }

    // Rule 6: Before a verb → pronoun subject, then noun subject
    if let Some(next) = next_word {
        if lexicon.has_type(next, &WordType::VerbSg) ||
           lexicon.has_type(next, &WordType::VerbPl) ||
           lexicon.has_type(next, &WordType::VerbBe) ||
           lexicon.has_type(next, &WordType::VerbIng) {
            if entry.types.contains(&WordType::PronounSubj) {
                return Some(WordType::PronounSubj);
            }
            if entry.types.contains(&WordType::NounSg) {
                return Some(WordType::NounSg);
            }
        }
    }

    // Rule 7: After a preposition → noun, then object pronoun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Preposition) {
            if entry.types.contains(&WordType::NounSg) {
                return Some(WordType::NounSg);
            }
            if entry.types.contains(&WordType::PronounObj) {
                return Some(WordType::PronounObj);
            }
        }
    }

    // Rule 8: After "to" → verb base form (infinitive)
    if prev_word == Some("to") && entry.types.contains(&WordType::VerbPl) {
        return Some(WordType::VerbPl);
    }

    // Default: first type in the list
    Some(entry.default.clone())
}

/// Get all possible types for a multi-definition word.
pub fn get_possible_types(word: &str) -> Vec<WordType> {
    MULTI_DEF_WORDS
        .iter()
        .find(|e| e.word == word)
        .map(|e| e.types.clone())
        .unwrap_or_default()
}

/// Check if a word has multiple possible parts of speech.
pub fn is_multi_def(word: &str) -> bool {
    MULTI_DEF_WORDS.iter().any(|e| e.word == word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::Lexicon;

    #[test]
    fn test_multi_def_lookup() {
        assert!(is_multi_def("run"));
        assert!(is_multi_def("fast"));
        assert!(is_multi_def("my"));
        assert!(is_multi_def("mother"));
        assert!(is_multi_def("brother"));
        assert!(!is_multi_def("definitely_not_ambiguous"));
    }

    #[test]
    fn test_possible_types() {
        let types = get_possible_types("run");
        assert_eq!(types.len(), 2);
        assert!(types.contains(&WordType::VerbPl));
        assert!(types.contains(&WordType::NounSg));
        
        let types = get_possible_types("my");
        assert_eq!(types.len(), 2);
        assert!(types.contains(&WordType::Determiner));
        assert!(types.contains(&WordType::PronounSubj));
        
        let types = get_possible_types("mother");
        assert_eq!(types.len(), 2);
        assert!(types.contains(&WordType::NounSg));
    }

    #[test]
    fn test_default_is_first() {
        let entry = MULTI_DEF_WORDS.iter().find(|e| e.word == "record").unwrap();
        assert_eq!(entry.default, WordType::VerbPl);

        let entry = MULTI_DEF_WORDS.iter().find(|e| e.word == "run").unwrap();
        assert_eq!(entry.default, WordType::VerbPl);
        
        let entry = MULTI_DEF_WORDS.iter().find(|e| e.word == "my").unwrap();
        assert_eq!(entry.default, WordType::Determiner);
        
        let entry = MULTI_DEF_WORDS.iter().find(|e| e.word == "mother").unwrap();
        assert_eq!(entry.default, WordType::NounSg);
    }
    
    #[test]
    fn test_disambiguation() {
        let mut lexicon = Lexicon::new();
        load_multi_def_words(&mut lexicon);
        
        // Add required types for testing
        lexicon.add_word("the", WordType::Determiner);
        lexicon.add_word("i", WordType::PronounSubj);
        
        // Test determiner + noun context
        let result = disambiguate(&lexicon, "run", Some("the"), None);
        assert_eq!(result, Some(WordType::NounSg));
        
        // Test pronoun + verb context  
        let result = disambiguate(&lexicon, "run", Some("i"), None);
        assert_eq!(result, Some(WordType::VerbPl));
    }
}