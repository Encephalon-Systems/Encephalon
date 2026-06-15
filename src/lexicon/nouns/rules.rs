// lexicon/nouns/rules.rs - Noun plural detection and suffix rules with multi-type support

use super::super::{Lexicon, WordType};
use super::animacy;
use std::collections::HashSet;
use once_cell::sync::Lazy;
use std::sync::Mutex;

// Irregular plurals: plural -> singular
const IRREGULAR_PLURALS: &[(&str, &str)] = &[
    ("men",        "man"),
    ("women",      "woman"),
    ("children",   "child"),
    ("people",     "person"),
    ("teeth",      "tooth"),
    ("feet",       "foot"),
    ("geese",      "goose"),
    ("mice",       "mouse"),
    ("lice",       "louse"),
    ("oxen",       "ox"),
    ("cacti",      "cactus"),
    ("alumni",     "alumnus"),
    ("fungi",      "fungus"),
    ("nuclei",     "nucleus"),
    ("stimuli",    "stimulus"),
    ("data",       "datum"),
    ("criteria",   "criterion"),
    ("phenomena",  "phenomenon"),
    ("analyses",   "analysis"),
    ("bases",      "basis"),
    ("crises",     "crisis"),
    ("diagnoses",  "diagnosis"),
    ("hypotheses", "hypothesis"),
    ("matrices",   "matrix"),
    ("media",      "medium"),
    ("memoranda",  "memorandum"),
    ("bacteria",   "bacterium"),
    // Words where the plural looks like a verb form — noun wins
    ("leaves",     "leaf"),
    ("knives",     "knife"),
    ("lives",      "life"),
    ("wives",      "wife"),
    ("wolves",     "wolf"),
    ("shelves",    "shelf"),
    ("halves",     "half"),
    ("calves",     "calf"),
    ("loaves",     "loaf"),
    ("scarves",    "scarf"),
];

// Common noun-forming suffixes — unknown words with these are likely NounSg
const NOUN_SUFFIXES: &[&str] = &[
    "tion", "sion", "ness", "ment", "ity", "ism", "ist",
    "er", "or", "ar", "eur", "ier",
    "age", "ance", "ence", "hood", "ship", "dom",
    "ology", "graphy", "phy", "ry", "ery", "ary",
    "ure", "ture", "ature", "iture",
    "ing",  // gerunds (running as a noun)
];

// Cache for detected plurals
static PLURAL_CACHE: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

pub fn load_irregular_plurals(lexicon: &mut Lexicon) {
    for (plural, singular) in IRREGULAR_PLURALS {
        // Singular should already be loaded; just add the plural form
        lexicon.add_word(plural, WordType::NounPl);
        // Ensure singular is present too
        if !lexicon.has_type(singular, &WordType::NounSg) {
            lexicon.add_word(singular, WordType::NounSg);
        }
        // The plural shares the singular's animacy ("men" is animate like "man").
        if let Some(a) = animacy::lookup(singular) {
            animacy::tag(plural, a);
        }
    }
}

pub fn apply_plural_rules(lexicon: &mut Lexicon) {
    let singulars: Vec<String> = lexicon.list_words_by_type(&WordType::NounSg);
    let mut generated = 0;

    for sg in &singulars {
        let plural = make_plural(sg);
        if !lexicon.has_type(&plural, &WordType::NounPl) {
            lexicon.add_word(&plural, WordType::NounPl);
            generated += 1;
        }
        // Carry the singular's animacy onto its plural so plural subjects
        // ("the dogs bark", "the rocks fall") get the same reasoning.
        if let Some(a) = animacy::lookup(sg) {
            animacy::tag(&plural, a);
        }
    }

    println!("   ✓ Generated {} plural noun forms", generated);
}

/// Generate the plural form of a singular noun.
pub fn make_plural(word: &str) -> String {
    let w = word.to_lowercase();

    // -s, -sh, -ch, -x, -z → +es
    if w.ends_with('s') || w.ends_with("sh") || w.ends_with("ch")
        || w.ends_with('x') || w.ends_with('z')
    {
        return format!("{}es", w);
    }

    // consonant + y → -ies
    if w.ends_with('y') && w.len() > 1 {
        let prev = w.chars().rev().nth(1).unwrap_or('a');
        if !"aeiou".contains(prev) {
            return format!("{}ies", &w[..w.len() - 1]);
        }
    }

    // -f / -fe → -ves
    if w.ends_with("fe") {
        return format!("{}ves", &w[..w.len() - 2]);
    }
    if w.ends_with('f') && !w.ends_with("ff") && !w.ends_with("rf") && !w.ends_with("lf") {
        return format!("{}ves", &w[..w.len() - 1]);
    }

    // -o → +es for common words (just default +s; exceptions are in irregulars)
    // default: +s
    format!("{}s", w)
}

/// Detect if a word is a plural noun and return the inferred type.
pub fn detect_noun_form(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let word_lower = word.to_lowercase();
    
    // Check cache first
    if let Ok(cache) = PLURAL_CACHE.lock() {
        if cache.contains(&word_lower) {
            return Some(WordType::NounPl);
        }
    }
    
    // Already in lexicon — handled upstream
    if lexicon.has_type(&word_lower, &WordType::NounSg) || 
       lexicon.has_type(&word_lower, &WordType::NounPl) {
        return None;
    }

    // Check irregular plurals
    for (plural, singular) in IRREGULAR_PLURALS {
        if word_lower == *plural {
            // Only valid if singular is known
            if lexicon.has_type(singular, &WordType::NounSg) {
                if let Ok(mut cache) = PLURAL_CACHE.lock() {
                    cache.insert(word_lower.clone());
                }
                return Some(WordType::NounPl);
            }
        }
    }

    // Regular plural suffixes
    if let Some(sg) = strip_plural_suffix(&word_lower) {
        if lexicon.has_type(&sg, &WordType::NounSg) {
            if let Ok(mut cache) = PLURAL_CACHE.lock() {
                cache.insert(word_lower.clone());
            }
            return Some(WordType::NounPl);
        }
    }

    // Unknown word with a noun-forming suffix → probable NounSg
    for suffix in NOUN_SUFFIXES {
        if word_lower.ends_with(suffix) && word_lower.len() > suffix.len() + 1 {
            return Some(WordType::NounSg);
        }
    }

    None
}

/// Try to strip a plural suffix and return the candidate singular.
fn strip_plural_suffix(word: &str) -> Option<String> {
    // -ies → -y  (cities → city)
    if word.ends_with("ies") && word.len() > 3 {
        return Some(format!("{}y", &word[..word.len() - 3]));
    }
    // -ves → -f or -fe  (leaves → leaf, knives → knife)
    if word.ends_with("ves") && word.len() > 3 {
        let stem = &word[..word.len() - 3];
        // Try -f first
        let with_f = format!("{}f", stem);
        return Some(with_f);
    }
    // -es → strip -es, but only if remainder is a known noun
    if word.ends_with("es") && word.len() > 2 {
        let stripped = word[..word.len() - 2].to_string();
        // Check if stripping just 's' would work
        if stripped.ends_with('s') {
            let just_s = word[..word.len() - 1].to_string();
            return Some(just_s);
        }
        return Some(stripped);
    }
    // -s → strip -s
    if word.ends_with('s') && word.len() > 1 {
        let without_s = word[..word.len() - 1].to_string();
        // Handle special case: "dogs" -> "dog" (not "dog" with trailing s)
        if without_s.ends_with('s') {
            return Some(without_s);
        }
        return Some(without_s);
    }
    None
}

pub fn clear_noun_cache() {
    if let Ok(mut cache) = PLURAL_CACHE.lock() {
        cache.clear();
    }
}