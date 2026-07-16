// lexicon/numbers/cardinal.rs - Cardinal numbers with value parsing

use super::super::{Lexicon, WordType};

const BASIC_NUMBERS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
    "seventeen", "eighteen", "nineteen", "twenty", "thirty", "forty", "fifty",
    "sixty", "seventy", "eighty", "ninety",
];

const SCALE_NUMBERS: &[&str] = &[
    "hundred", "thousand", "million", "billion", "trillion",
];

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Number);
        lexicon.add_word(w, WordType::Adjective);
        lexicon.add_word(w, WordType::NounSg);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Basic numbers
    count += add(lexicon, BASIC_NUMBERS);
    
    // Scale numbers
    count += add(lexicon, SCALE_NUMBERS);
    
    // Compound numbers (twenty-one through ninety-nine)
    let tens_words = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let ones_words = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    
    let mut compounds = Vec::new();
    for tens in tens_words {
        for ones in ones_words {
            compounds.push(format!("{}-{}", tens, ones));
        }
    }
    
    let compound_refs: Vec<&str> = compounds.iter().map(|s| s.as_str()).collect();
    count += add(lexicon, &compound_refs);
    
    count
}

pub fn is_number(word: &str) -> bool {
    let word_lower = word.to_lowercase();

    BASIC_NUMBERS.contains(&word_lower.as_str()) ||
    SCALE_NUMBERS.contains(&word_lower.as_str()) ||
    // A hyphenated word is a number only when BOTH halves are themselves numbers
    // ("twenty-five", "thirty-second") — not any hyphenated compound, or
    // "self-sufficient" / "anti-slavery" / "well-known" mis-tag as Number.
    ({
        let parts: Vec<&str> = word_lower.split('-').collect();
        parts.len() == 2
            && parse_number_value(parts[0]).is_some()
            && parse_number_value(parts[1]).is_some()
    }) ||
    is_digit_numeral(&word_lower) ||
    is_roman_word(&word_lower)
}

/// Recognise Roman numerals ("II", "IV", "XIV", "MCMXLV") as numbers.
///
/// This is the per-word path, so it survives the clause re-resolves that peel
/// adjuncts — the capitalization mask does NOT (it is length-guarded, so a
/// shorter segment silently loses it, and "IV" would flip back to Unknown
/// mid-validation). `is_number` is only consulted after the registered-word and
/// dynamic noun/verb/adjective lookups have all missed, so ordinary words that
/// happen to parse as numerals ("mix" = MIX = 1009, "dim", "civil") keep their
/// real reading and never reach here.
///
/// Length >= 3 is the guard that matters, and it is deliberately stricter than
/// it looks. One- and two-letter numerals are exactly the tokens the tagger
/// relies on to infer NAMES: an unknown capitalized token becomes a ProperNoun,
/// which is how "Xi Jinping", "Li Wei" and the initials in "Plessy v. Ferguson"
/// / "Malcolm X" resolve. Claiming those here as numbers measurably broke all of
/// them. Short numerals are still read as numbers when they are written in ALL
/// CAPS ("World War II", "Chapter IV") — see the Roman branch of the
/// capitalization rules in resolve_sentence, where all-caps IS the evidence that
/// distinguishes the numeral XI from the name Xi. This function only claims what
/// no reasonable name looks like: III, VIII, XIV, MCMXLV.
fn is_roman_word(w: &str) -> bool {
    w.chars().count() >= 3 && super::roman::is_roman_numeral(w)
}

/// Recognise written numerals: bare digit strings ("1830", "28"), comma- or
/// period-grouped figures ("1,000", "10.5"), and decade forms ("1820s",
/// "1930s"). Real prose is full of these — years especially — and without this
/// they fall through to Unknown, sinking any sentence that mentions a date.
fn is_digit_numeral(w: &str) -> bool {
    // Strip a trailing plural "s" for decades ("1820s") and an optional ordinal
    // suffix ("21st", "3rd", "2nd", "4th").
    let core = w
        .strip_suffix("s")
        .or_else(|| w.strip_suffix("st"))
        .or_else(|| w.strip_suffix("nd"))
        .or_else(|| w.strip_suffix("rd"))
        .or_else(|| w.strip_suffix("th"))
        .unwrap_or(w);
    let core = core.trim_end_matches('%');
    !core.is_empty()
        && core.chars().any(|c| c.is_ascii_digit())
        && core.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '.')
}

/// Parse a number word and return its numeric value
pub fn parse_number_value(word: &str) -> Option<u64> {
    let word_lower = word.to_lowercase();
    
    // Basic numbers
    match word_lower.as_str() {
        "zero" => Some(0), "one" => Some(1), "two" => Some(2),
        "three" => Some(3), "four" => Some(4), "five" => Some(5),
        "six" => Some(6), "seven" => Some(7), "eight" => Some(8),
        "nine" => Some(9), "ten" => Some(10), "eleven" => Some(11),
        "twelve" => Some(12), "thirteen" => Some(13), "fourteen" => Some(14),
        "fifteen" => Some(15), "sixteen" => Some(16), "seventeen" => Some(17),
        "eighteen" => Some(18), "nineteen" => Some(19), "twenty" => Some(20),
        "thirty" => Some(30), "forty" => Some(40), "fifty" => Some(50),
        "sixty" => Some(60), "seventy" => Some(70), "eighty" => Some(80),
        "ninety" => Some(90), "hundred" => Some(100), "thousand" => Some(1000),
        "million" => Some(1_000_000), "billion" => Some(1_000_000_000),
        "trillion" => Some(1_000_000_000_000),
        _ => {
            // Handle hyphenated numbers like "twenty-one"
            if word_lower.contains('-') {
                let parts: Vec<&str> = word_lower.split('-').collect();
                if parts.len() == 2 {
                    if let (Some(tens), Some(ones)) = (parse_number_value(parts[0]), parse_number_value(parts[1])) {
                        return Some(tens + ones);
                    }
                }
            }
            None
        }
    }
}

/// Check if a number word represents a plural quantity (> 1)
pub fn is_plural_number(word: &str) -> bool {
    parse_number_value(word).map(|v| v > 1).unwrap_or(false)
}

/// Check if a number word represents a singular quantity (1)
pub fn is_singular_number(word: &str) -> bool {
    parse_number_value(word).map(|v| v == 1).unwrap_or(false)
}

/// Check if a number word represents zero
pub fn is_zero_number(word: &str) -> bool {
    parse_number_value(word).map(|v| v == 0).unwrap_or(false)
}