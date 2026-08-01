// src/utils/mod.rs - Utility functions for the grammar system

use colored::Colorize;
use std::io::Write;

mod log;
pub use log::ValidationLogger;

/// Split a sentence into words (handles punctuation)
pub fn split_words(sentence: &str) -> Vec<String> {
    sentence
        .split_whitespace()
        .map(|word| {
            // Keep the possessive clitic "'s" as an intact token; for everything
            // else strip surrounding punctuation (including stray apostrophes).
            if word == "'s" {
                return word.to_string();
            }
            word.trim_matches(&[',', '.', '!', '?', ';', ':', '"', '\'', '(', ')'][..])
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Split a block of text into individual sentences on terminal punctuation
/// (`.`, `?`, `!`), keeping the terminator attached to its sentence so that
/// downstream question/exclamation detection still works. A `.` flanked by
/// digits ("2.5") is treated as a decimal point, not a sentence boundary, and a
/// run of terminators ("?!", "...") closes a single sentence. Returns the
/// trimmed, non-empty sentences; input with no terminator yields one element
/// (the whole trimmed input).
pub fn split_sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        current.push(c);
        if matches!(c, '.' | '?' | '!') {
            // A '.' between two digits is a decimal point, not a terminator.
            let is_decimal = c == '.'
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && i + 1 < chars.len()
                && chars[i + 1].is_ascii_digit();
            if !is_decimal {
                // Absorb any run of further terminators ("?!", "...").
                while i + 1 < chars.len() && matches!(chars[i + 1], '.' | '?' | '!') {
                    i += 1;
                    current.push(chars[i]);
                }
                // Close the sentence only at end-of-input or before whitespace,
                // so an abbreviation glued to the next token isn't split.
                if i + 1 >= chars.len() || chars[i + 1].is_whitespace() {
                    let trimmed = current.trim();
                    if !trimmed.is_empty() {
                        sentences.push(trimmed.to_string());
                    }
                    current.clear();
                }
            }
        }
        i += 1;
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        sentences.push(trimmed.to_string());
    }
    sentences
}

/// Expand contracted forms into their full multi-token equivalents so that the
/// authored patterns (which are written for the expanded forms, e.g.
/// `Pro.subj + VerbBe + Adj` for "I'm ready", or `VerbBe + Adverb + Pro` for
/// "isn't he") actually match. Without this step every contraction tokenises as
/// a single Unknown atom and the whole contraction / negative-question pattern
/// family is dead.
///
/// Only an explicit whitelist is expanded. Possessive/ambiguous `'s` on common
/// nouns ("the dog's bone") is deliberately left untouched — we expand `'s` only
/// on the closed set of pronoun/expletive hosts where it can only be is/has.
/// Genuinely ambiguous hosts ('d = would/had, 's = is/has) are expanded to one
/// reading; both readings share the same coarse POS shape, so grammaticality is
/// unaffected.
pub fn expand_contractions(words: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(words.len() + 2);
    for w in words {
        match expand_one(&w) {
            Some(parts) => out.extend(parts.into_iter().map(String::from)),
            None => out.push(w),
        }
    }
    out
}

/// Returns the expansion of a single contracted token, or `None` if it is not a
/// recognised contraction (and should pass through unchanged).
pub(crate) fn expand_one(w: &str) -> Option<Vec<&'static str>> {
    let parts: Vec<&'static str> = match w {
        // --- n't (negation) -------------------------------------------------
        "isn't"      => vec!["is", "not"],
        "aren't"     => vec!["are", "not"],
        "wasn't"     => vec!["was", "not"],
        "weren't"    => vec!["were", "not"],
        "don't"      => vec!["do", "not"],
        "doesn't"    => vec!["does", "not"],
        "didn't"     => vec!["did", "not"],
        "haven't"    => vec!["have", "not"],
        "hasn't"     => vec!["has", "not"],
        "hadn't"     => vec!["had", "not"],
        "won't"      => vec!["will", "not"],
        "wouldn't"   => vec!["would", "not"],
        "can't"      => vec!["can", "not"],
        "cannot"     => vec!["can", "not"],
        "couldn't"   => vec!["could", "not"],
        "shouldn't"  => vec!["should", "not"],
        "mustn't"    => vec!["must", "not"],
        "mightn't"   => vec!["might", "not"],
        "needn't"    => vec!["need", "not"],
        "shan't"     => vec!["shall", "not"],
        "daren't"    => vec!["dare", "not"],
        "ain't"      => vec!["is", "not"],
        // Informal reductions. Not contractions in the apostrophe sense, but
        // the same job: without these "Don't you wanna see?" tags `wanna` as a
        // NOUN and the clause loses its verb. `ain't` above already sets the
        // policy that nonstandard-but-real forms are expanded rather than
        // refused; these follow it.
        "wanna"      => vec!["want", "to"],
        "gonna"      => vec!["going", "to"],
        "gotta"      => vec!["got", "to"],
        // --- 'm / 're / 've / 'll / 'd / 's ---------------------------------
        "i'm"        => vec!["i", "am"],
        "you're"     => vec!["you", "are"],
        "we're"      => vec!["we", "are"],
        "they're"    => vec!["they", "are"],
        "who're"     => vec!["who", "are"],
        "i've"       => vec!["i", "have"],
        "you've"     => vec!["you", "have"],
        "we've"      => vec!["we", "have"],
        "they've"    => vec!["they", "have"],
        "would've"   => vec!["would", "have"],
        "could've"   => vec!["could", "have"],
        "should've"  => vec!["should", "have"],
        "might've"   => vec!["might", "have"],
        "must've"    => vec!["must", "have"],
        "i'll"       => vec!["i", "will"],
        "you'll"     => vec!["you", "will"],
        "he'll"      => vec!["he", "will"],
        "she'll"     => vec!["she", "will"],
        "it'll"      => vec!["it", "will"],
        "we'll"      => vec!["we", "will"],
        "they'll"    => vec!["they", "will"],
        "that'll"    => vec!["that", "will"],
        "who'll"     => vec!["who", "will"],
        "i'd"        => vec!["i", "would"],
        "you'd"      => vec!["you", "would"],
        "he'd"       => vec!["he", "would"],
        "she'd"      => vec!["she", "would"],
        "it'd"       => vec!["it", "would"],
        "we'd"       => vec!["we", "would"],
        "they'd"     => vec!["they", "would"],
        // 's hosts limited to pronouns/expletives (never possessive nouns)
        "he's"       => vec!["he", "is"],
        "she's"      => vec!["she", "is"],
        "it's"       => vec!["it", "is"],
        "that's"     => vec!["that", "is"],
        "who's"      => vec!["who", "is"],
        "what's"     => vec!["what", "is"],
        "there's"    => vec!["there", "is"],
        "here's"     => vec!["here", "is"],
        "let's"      => vec!["let", "us"],
        _ => return None,
    };
    Some(parts)
}

/// Convert a string to lowercase for consistent processing
pub fn downcase_atom(s: &str) -> String {
    s.to_lowercase()
}

/// Capitalize the first letter of a string
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => s.to_string(),
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.extend(chars);
            result
        }
    }
}

/// Fix article usage (a/an) based on the following word's sound
/// Converts "a apple" → "an apple" and "an cat" → "a cat"
pub fn fix_articles(sentence: &str) -> String {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut result = Vec::new();
    let mut i = 0;
    
    while i < words.len() {
        let word = words[i];
        
        // Check for "a" followed by a vowel sound
        if word.to_lowercase() == "a" && i + 1 < words.len() {
            let next_word = words[i + 1];
            if starts_with_vowel_sound(next_word) {
                result.push("an".to_string());
                i += 1;
                continue;
            }
        }
        
        // Check for "an" followed by a consonant sound
        if word.to_lowercase() == "an" && i + 1 < words.len() {
            let next_word = words[i + 1];
            if !starts_with_vowel_sound(next_word) {
                result.push("a".to_string());
                i += 1;
                continue;
            }
        }
        
        result.push(word.to_string());
        i += 1;
    }
    
    result.join(" ")
}

/// Words whose first LETTER is a vowel but whose first SOUND is not: the "yoo"
/// words (a university, a uniform) and the "w" words (a one-way street).
///
/// Matched as prefixes so inflections come along, which means each entry has to
/// be cut short of any word that diverges. `unif`/`unio`/`unic` rather than a
/// blanket `uni`, because un- + i- words (unimportant, uninterested) are plain
/// /ʌn/ and take "an". Bare `eu` is safe: every English eu- word is /juː/.
const CONSONANT_SOUND_PREFIXES: &[&str] = &[
    "eu", "ubiquit", "ukulele", "unan", "unic", "unif", "unil", "unio", "uniqu",
    "unis", "unit", "univers", "uranium", "urea", "ureth", "urin", "usab",
    "usag", "use", "usual", "usur", "utensil", "uter", "utili", "utopia",
];

/// Words whose first LETTER is a consonant but whose first SOUND is a vowel:
/// silent h. `honor` covers honorable/honorary, `hour` covers hourly.
const VOWEL_SOUND_PREFIXES: &[&str] =
    &["hour", "honor", "honour", "honest", "heir", "herb"];

/// Does `word` begin with a vowel SOUND? This is the a/an rule.
///
/// The exceptions are consulted BEFORE the vowel-letter test, and that ordering
/// is the whole point. Every entry in `CONSONANT_SOUND_PREFIXES` starts with a
/// vowel letter, so a leading `matches!(first, 'a'|'e'|'i'|'o'|'u')` returns
/// early and makes the list unreachable — which is exactly the bug this
/// function was consolidated to fix. Three copies of it had drifted apart and
/// all three had that dead branch, so the engine demanded "an university" and
/// rejected "A university opened." See `examples/probe_vowel_sound.rs`.
pub fn starts_with_vowel_sound(word: &str) -> bool {
    let lower = word.to_lowercase();

    // "one"/"once" sound like wun-/wuns-, but only as themselves: a prefix test
    // would also swallow onerous (/ˈɒn-/), which takes "an".
    let stem = lower.trim_end_matches(|c: char| !c.is_ascii_alphabetic());
    if matches!(stem, "one" | "ones" | "once" | "oneself") || stem.starts_with("one-") {
        return false;
    }

    if CONSONANT_SOUND_PREFIXES.iter().any(|p| lower.starts_with(p)) {
        return false;
    }
    if VOWEL_SOUND_PREFIXES.iter().any(|p| lower.starts_with(p)) {
        return true;
    }

    matches!(
        lower.chars().next().unwrap_or(' '),
        'a' | 'e' | 'i' | 'o' | 'u'
    )
}

/// Levenshtein distance for spelling suggestions
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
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

// ============================================================================
// CONSOLE MODE
// ============================================================================

/// Simple console for interactive mode
pub struct Console {
    running: bool,
}

impl Console {
    pub fn new() -> Self {
        Self { running: false }
    }
    
    pub fn start(&mut self) {
        self.running = true;
        println!("🎮 Entering console mode. Type 'exit' to return.");
        
        while self.running {
            print!("{} ", "console>".purple().bold());
            let _ = std::io::stdout().flush();
            
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            
            if input == "exit" || input == ":exit" {
                self.running = false;
            } else if !input.is_empty() {
                println!("  Console received: {}", input);
            }
        }
    }
}
#[cfg(test)]
mod sentence_split_tests {
    use super::split_sentences;

    #[test]
    fn splits_on_each_terminator() {
        assert_eq!(
            split_sentences("The cat sleeps. The dogs run! Where is the station?"),
            vec![
                "The cat sleeps.",
                "The dogs run!",
                "Where is the station?",
            ]
        );
    }

    #[test]
    fn single_sentence_passes_through() {
        assert_eq!(split_sentences("The cat sleeps."), vec!["The cat sleeps."]);
        // No terminator at all still yields the whole trimmed input.
        assert_eq!(split_sentences("  hello world  "), vec!["hello world"]);
    }

    #[test]
    fn decimal_point_is_not_a_boundary() {
        assert_eq!(split_sentences("3.5 + 1.5 = 5"), vec!["3.5 + 1.5 = 5"]);
    }

    #[test]
    fn terminator_run_closes_one_sentence() {
        assert_eq!(
            split_sentences("Really?! Yes... Sure."),
            vec!["Really?!", "Yes...", "Sure."]
        );
    }

    #[test]
    fn period_not_followed_by_whitespace_does_not_split() {
        // Periods glued to the surrounding letters (an abbreviation) are not
        // sentence boundaries.
        assert_eq!(split_sentences("U.S.A is big"), vec!["U.S.A is big"]);
    }

    #[test]
    fn empty_input_yields_nothing() {
        assert!(split_sentences("   ").is_empty());
    }
}

#[cfg(test)]
mod vowel_sound_tests {
    use super::starts_with_vowel_sound;

    /// The exception lists must be REACHABLE. Every word here starts with a
    /// vowel letter, so each of these assertions failed while the lists sat
    /// below an early return on the first character.
    #[test]
    fn vowel_letter_with_consonant_sound_takes_a() {
        for w in [
            "university", "universities", "uniform", "union", "unicorn", "unit",
            "universe", "unique", "utility", "uterus", "utopia", "ukulele",
            "usual", "useful", "user", "uranium", "europe", "european", "euro",
            "euphemism", "eulogy", "one", "once", "one-way",
        ] {
            assert!(!starts_with_vowel_sound(w), "{w} should take 'a'");
        }
    }

    /// The control side: same initial letters, genuine vowel sounds. These
    /// passed before too — they are here so a future "fix" that simply deletes
    /// the exception lists cannot go unnoticed.
    #[test]
    fn vowel_letter_with_vowel_sound_takes_an() {
        for w in [
            "umbrella", "understanding", "uncle", "urge", "urn", "onion",
            "onerous", "evening", "orange", "apple", "hour", "honest",
            "honorable", "hourly", "heir",
        ] {
            assert!(starts_with_vowel_sound(w), "{w} should take 'an'");
        }
    }

    /// un- + i- words are /ʌn/, not /juː/ — the reason the u- entries are cut
    /// short of a blanket "uni" prefix.
    #[test]
    fn un_prefixed_words_are_not_yoo_words() {
        for w in ["unimportant", "uninterested", "uninformed", "unintended"] {
            assert!(starts_with_vowel_sound(w), "{w} should take 'an'");
        }
    }

    #[test]
    fn plain_consonants_take_a() {
        for w in ["cat", "house", "dog", "history"] {
            assert!(!starts_with_vowel_sound(w), "{w} should take 'a'");
        }
    }
}
