// lexicon/numbers/roman.rs - Arabic <-> Roman numeral conversion
//
// Standard Roman numerals cover 1..=3999 (there is no classical symbol for zero
// and no standard way to write 4000+ without overlines). As an extension we
// accept the medieval Latin "N" (for *nulla*) as zero. Conversion is rejected
// with `None` outside the range 0..=3999 or on malformed input.

/// The medieval Latin symbol for zero (*nulla*). There is no classical Roman
/// numeral for zero; "N" was used by medieval computists (e.g. Bede).
pub const ZERO_SYMBOL: &str = "N";

/// Symbol/value pairs ordered high to low, including the subtractive forms
/// (IV, IX, XL, ...). Driving both directions off this one table keeps the
/// conversions consistent.
const NUMERALS: &[(u32, &str)] = &[
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

/// The smallest representable value (zero, written "N").
pub const MIN_ROMAN: u32 = 0;
/// The largest value standard Roman numerals can represent.
pub const MAX_ROMAN: u32 = 3999;

/// Convert an Arabic numeral to its Roman form.
///
/// Returns `None` if `n` is outside the representable range (0..=3999). Zero is
/// rendered as "N" (medieval Latin *nulla*); see [`ZERO_SYMBOL`].
///
/// ```
/// use lexicon_grammaticae::lexicon::numbers::roman::arabic_to_roman;
/// assert_eq!(arabic_to_roman(2024).as_deref(), Some("MMXXIV"));
/// assert_eq!(arabic_to_roman(0).as_deref(), Some("N"));
/// assert_eq!(arabic_to_roman(4000), None);
/// ```
pub fn arabic_to_roman(n: u32) -> Option<String> {
    if n > MAX_ROMAN {
        return None;
    }
    if n == 0 {
        return Some(ZERO_SYMBOL.to_string());
    }
    let mut remaining = n;
    let mut out = String::new();
    for &(value, symbol) in NUMERALS {
        while remaining >= value {
            out.push_str(symbol);
            remaining -= value;
        }
    }
    Some(out)
}

/// Single-symbol value, or `None` for any non-Roman character.
fn symbol_value(c: char) -> Option<u32> {
    match c.to_ascii_uppercase() {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        'C' => Some(100),
        'D' => Some(500),
        'M' => Some(1000),
        _ => None,
    }
}

/// Convert a Roman numeral to its Arabic value.
///
/// Parsing is strict: the input must be a *canonical* Roman numeral. Malformed
/// strings ("IIII", "IC", "VV"), empty strings, and anything containing
/// non-Roman characters return `None`. Leading/trailing whitespace and case are
/// ignored ("  xiv " -> 14). The medieval zero symbol "N" maps to 0.
///
/// ```
/// use lexicon_grammaticae::lexicon::numbers::roman::roman_to_arabic;
/// assert_eq!(roman_to_arabic("MMXXIV"), Some(2024));
/// assert_eq!(roman_to_arabic("N"), Some(0));
/// assert_eq!(roman_to_arabic("IIII"), None); // not canonical
/// ```
pub fn roman_to_arabic(s: &str) -> Option<u32> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case(ZERO_SYMBOL) {
        return Some(0);
    }

    // Standard left-to-right scan: a symbol smaller than the one to its right is
    // subtracted, otherwise added. Reject any non-Roman character. Accumulate in
    // i64 because a leading subtractive pair (e.g. "XL") makes the running total
    // dip negative before later symbols bring it back up.
    let values: Vec<u32> = trimmed.chars().map(symbol_value).collect::<Option<_>>()?;
    let mut total: i64 = 0;
    for i in 0..values.len() {
        if i + 1 < values.len() && values[i] < values[i + 1] {
            total -= values[i] as i64;
        } else {
            total += values[i] as i64;
        }
    }
    let total = u32::try_from(total).ok()?;

    // Round-trip check: the only way to be sure the input was canonical (no
    // "IIII", "IC", "VV", etc.) is that re-encoding the value reproduces it.
    if arabic_to_roman(total)?.eq_ignore_ascii_case(trimmed) {
        Some(total)
    } else {
        None
    }
}

/// Whether `s` is a valid, canonical Roman numeral.
pub fn is_roman_numeral(s: &str) -> bool {
    roman_to_arabic(s).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_to_roman_known_values() {
        assert_eq!(arabic_to_roman(1).as_deref(), Some("I"));
        assert_eq!(arabic_to_roman(4).as_deref(), Some("IV"));
        assert_eq!(arabic_to_roman(9).as_deref(), Some("IX"));
        assert_eq!(arabic_to_roman(40).as_deref(), Some("XL"));
        assert_eq!(arabic_to_roman(90).as_deref(), Some("XC"));
        assert_eq!(arabic_to_roman(2024).as_deref(), Some("MMXXIV"));
        assert_eq!(arabic_to_roman(3999).as_deref(), Some("MMMCMXCIX"));
    }

    #[test]
    fn arabic_to_roman_out_of_range() {
        assert_eq!(arabic_to_roman(4000), None);
        assert_eq!(arabic_to_roman(10000), None);
    }

    #[test]
    fn zero_uses_nulla_symbol() {
        assert_eq!(arabic_to_roman(0).as_deref(), Some("N"));
        assert_eq!(roman_to_arabic("N"), Some(0));
        assert_eq!(roman_to_arabic("n"), Some(0));
        assert_eq!(roman_to_arabic(" N "), Some(0));
        assert!(is_roman_numeral("N"));
        // "N" is standalone only — it does not combine with other numerals.
        assert_eq!(roman_to_arabic("NI"), None);
        assert_eq!(roman_to_arabic("IN"), None);
    }

    #[test]
    fn roman_to_arabic_known_values() {
        assert_eq!(roman_to_arabic("I"), Some(1));
        assert_eq!(roman_to_arabic("IV"), Some(4));
        assert_eq!(roman_to_arabic("MMXXIV"), Some(2024));
        assert_eq!(roman_to_arabic("MMMCMXCIX"), Some(3999));
    }

    #[test]
    fn roman_to_arabic_is_lenient_about_case_and_space() {
        assert_eq!(roman_to_arabic("  xiv "), Some(14));
        assert_eq!(roman_to_arabic("mmxxiv"), Some(2024));
    }

    #[test]
    fn roman_to_arabic_rejects_malformed() {
        assert_eq!(roman_to_arabic(""), None);
        assert_eq!(roman_to_arabic("IIII"), None);
        assert_eq!(roman_to_arabic("VV"), None);
        assert_eq!(roman_to_arabic("IC"), None);
        assert_eq!(roman_to_arabic("ABC"), None);
        assert_eq!(roman_to_arabic("XI1"), None);
    }

    #[test]
    fn round_trips_across_full_range() {
        for n in MIN_ROMAN..=MAX_ROMAN {
            let roman = arabic_to_roman(n).expect("in range");
            assert_eq!(roman_to_arabic(&roman), Some(n), "round trip failed at {n}");
        }
    }

    #[test]
    fn is_roman_numeral_basics() {
        assert!(is_roman_numeral("XLII"));
        assert!(!is_roman_numeral("hello"));
    }
}
