// lexicon/verbs/rules.rs - Robust verb detection with multi-type support
// FIXED: Irregular verbs are excluded from regular rule application

use super::super::{Lexicon, WordType};
use std::collections::HashSet;
use once_cell::sync::Lazy;
use std::sync::Mutex;

static VERB_CACHE: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

// Irregular verb base forms that should skip regular conjugation
const IRREGULAR_BASES: &[&str] = &[
    "be", "have", "do", "go", "see", "run", "eat", "drink", "sing", "fly", "swim",
    "take", "give", "make", "say", "think", "know", "buy", "bring", "begin", "come",
    "write", "read", "speak", "break", "choose", "drive", "fall", "forget", "freeze",
    "grow", "hide", "ride", "ring", "rise", "shake", "shoot", "shrink", "sink",
    "sit", "sleep", "steal", "stick", "strike", "sweep", "swing", "teach", "tear",
    "tell", "throw", "understand", "wake", "wear", "win", "wind", "withdraw",
];

// Irregular past forms that should not be generated as regular -ed
const IRREGULAR_PASTS: &[&str] = &[
    "had", "went", "saw", "ran", "ate", "drank", "sang", "flew", "swam", "took",
    "gave", "made", "said", "thought", "knew", "bought", "brought", "began", "came",
    "wrote", "read", "spoke", "broke", "chose", "drove", "fell", "forgot", "froze",
    "grew", "hid", "rode", "rang", "rose", "shook", "shot", "shrank", "sank", "sat",
    "slept", "stole", "stuck", "struck", "swept", "swung", "taught", "tore", "told",
    "threw", "understood", "woke", "wore", "won", "wound", "withdrew",
    // Past participles
    "been", "gone", "seen", "eaten", "drunk", "sung", "flown", "swum", "written",
    "spoken", "broken", "chosen", "driven", "fallen", "forgotten", "frozen", "grown",
    "hidden", "ridden", "rung", "risen", "shaken", "shot", "shrunk", "sunk", "stolen",
    "torn", "thrown", "woken", "worn", "withdrawn",
];

pub fn get_base_verbs_for_debug(lexicon: &Lexicon) -> Vec<String> {
    lexicon.list_words_by_type(&WordType::VerbPl)
}

fn is_base(lexicon: &Lexicon, word: &str) -> bool {
    lexicon.has_type(word, &WordType::VerbBase) || lexicon.has_type(word, &WordType::VerbPl)
}

fn is_irregular_base(word: &str) -> bool {
    IRREGULAR_BASES.contains(&word)
}

fn is_irregular_past(word: &str) -> bool {
    IRREGULAR_PASTS.contains(&word)
}

pub fn apply_regular_rules(lexicon: &mut Lexicon) {
    let base_verbs: Vec<String> = lexicon.list_words_by_type(&WordType::VerbPl);
    let mut generated = 0;

    for base in &base_verbs {
        // Skip irregular verbs
        if is_irregular_base(base) {
            continue;
        }
        
        // Skip 'be' and its forms
        if base == "be" || base == "am" || base == "is" || base == "are" 
           || base == "was" || base == "were" {
            continue;
        }
        
        // -ing form gets its own type now
        let ing = make_ing_form(base);
        if !lexicon.has_type(&ing, &WordType::VerbIng) {
            lexicon.add_word(&ing, WordType::VerbIng);
            generated += 1;
        }
        
        let s_form = make_s_form(base);
        if !lexicon.has_type(&s_form, &WordType::VerbSg) {
            lexicon.add_word(&s_form, WordType::VerbSg);
            generated += 1;
        }
        
        let ed_form = make_ed_form(base);
        if !lexicon.has_type(&ed_form, &WordType::VerbPast) && !is_irregular_past(&ed_form) {
            lexicon.add_word(&ed_form, WordType::VerbPast);
            generated += 1;
        }
    }

    println!("   ✓ Generated {} regular verb forms", generated);
}

fn make_ing_form(base: &str) -> String {
    // e-drop: dance -> dancing
    if base.ends_with('e') && !base.ends_with("ee") && !base.ends_with("oe") {
        return format!("{}ing", &base[..base.len() - 1]);
    }
    // Double consonant for single-syllable words ending consonant-vowel-consonant
    if base.len() >= 3 && is_cvc(base) {
        let last_char = base.chars().last().unwrap();
        return format!("{}{}ing", base, last_char);
    }
    format!("{}ing", base)
}

fn make_s_form(base: &str) -> String {
    // -s, -sh, -ch, -x, -z, -o → +es
    if base.ends_with('s') || base.ends_with("sh") || base.ends_with("ch")
        || base.ends_with('x') || base.ends_with('z') || base.ends_with('o')
    {
        return format!("{}es", base);
    }
    // consonant + y → -ies
    if base.ends_with('y') && base.len() > 1 {
        let prev = base.chars().rev().nth(1).unwrap_or('a');
        if !"aeiou".contains(prev) {
            return format!("{}ies", &base[..base.len() - 1]);
        }
    }
    format!("{}s", base)
}

fn make_ed_form(base: &str) -> String {
    // e-drop: dance -> danced
    if base.ends_with('e') {
        return format!("{}d", base);
    }
    // Double consonant for CVC words
    if base.len() >= 3 && is_cvc(base) {
        let last_char = base.chars().last().unwrap();
        return format!("{}{}ed", base, last_char);
    }
    // y -> ied
    if base.ends_with('y') && base.len() > 1 {
        let prev = base.chars().rev().nth(1).unwrap_or('a');
        if !"aeiou".contains(prev) {
            return format!("{}ied", &base[..base.len() - 1]);
        }
    }
    format!("{}ed", base)
}

fn is_cvc(word: &str) -> bool {
    if word.len() < 3 {
        return false;
    }
    let chars: Vec<char> = word.chars().collect();
    let last = chars.len() - 1;
    let is_vowel = |c: char| "aeiou".contains(c);
    
    !is_vowel(chars[last-2]) && is_vowel(chars[last-1]) && !is_vowel(chars[last])
}

pub fn detect_verb_form(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let word_lower = word.to_lowercase();
    
    // Check cache
    if let Ok(cache) = VERB_CACHE.lock() {
        if cache.contains(&word_lower) {
            return Some(WordType::VerbPl);
        }
    }
    
    // Check if this is an irregular past form
    if is_irregular_past(&word_lower) {
        cache_verb(&word_lower);
        return Some(WordType::VerbPast);
    }
    
    // -ing: returns VerbIng
    if word_lower.ends_with("ing") && word_lower.len() > 3 {
        let stem = &word_lower[..word_lower.len() - 3];
        if is_base(lexicon, stem) && !is_irregular_base(stem) {
            cache_verb(&word_lower);
            return Some(WordType::VerbIng);
        }
        // e-drop: dancing → danc → dance
        let with_e = format!("{}e", stem);
        if is_base(lexicon, &with_e) && !is_irregular_base(&with_e) {
            cache_verb(&word_lower);
            return Some(WordType::VerbIng);
        }
        // doubled consonant: running → runn → run
        if stem.len() > 1 {
            let undoubled = &stem[..stem.len() - 1];
            if is_base(lexicon, undoubled) && !is_irregular_base(undoubled) {
                cache_verb(&word_lower);
                return Some(WordType::VerbIng);
            }
        }
    }

    // -s / -es / -ies (study→studies, fly→flies)
    if word_lower.ends_with('s') && word_lower.len() > 1 {
        let without_s = &word_lower[..word_lower.len() - 1];
        if is_base(lexicon, without_s) && !is_irregular_base(without_s) {
            cache_verb(&word_lower);
            return Some(WordType::VerbSg);
        }
        if word_lower.ends_with("es") && word_lower.len() > 2 {
            let without_es = &word_lower[..word_lower.len() - 2];
            if is_base(lexicon, without_es) && !is_irregular_base(without_es) {
                cache_verb(&word_lower);
                return Some(WordType::VerbSg);
            }
        }
        if word_lower.ends_with("ies") && word_lower.len() > 3 {
            let with_y = format!("{}y", &word_lower[..word_lower.len() - 3]);
            if is_base(lexicon, &with_y) && !is_irregular_base(&with_y) {
                cache_verb(&word_lower);
                return Some(WordType::VerbSg);
            }
        }
    }

    // -ed: strip suffix, then try e-drop (dance→danced)
    if word_lower.ends_with("ed") && word_lower.len() > 2 && !is_irregular_past(&word_lower) {
        let without_ed = &word_lower[..word_lower.len() - 2];
        if is_base(lexicon, without_ed) && !is_irregular_base(without_ed) {
            cache_verb(&word_lower);
            return Some(WordType::VerbPast);
        }
        let with_e = format!("{}e", without_ed);
        if is_base(lexicon, &with_e) && !is_irregular_base(&with_e) {
            cache_verb(&word_lower);
            return Some(WordType::VerbPast);
        }
        // Handle doubled consonant
        if without_ed.len() > 1 {
            let undoubled = &without_ed[..without_ed.len() - 1];
            if is_base(lexicon, undoubled) && !is_irregular_base(undoubled) {
                cache_verb(&word_lower);
                return Some(WordType::VerbPast);
            }
        }
    }

    None
}

fn cache_verb(word: &str) {
    if let Ok(mut cache) = VERB_CACHE.lock() {
        cache.insert(word.to_string());
    }
}

pub fn clear_verb_cache() {
    if let Ok(mut cache) = VERB_CACHE.lock() {
        cache.clear();
    }
}