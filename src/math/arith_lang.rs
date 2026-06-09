// src/math/arith_lang.rs - Recognise arithmetic statements written with symbols,
// number words, or any mix of the two, e.g.
//   "2 + 2 = 4"
//   "two plus two equals four"
//   "2 plus two = four"
//
// The approach normalises every token to a symbolic math token (number words ->
// digits, operator words -> +-*/, "equals"/"is" -> =). If *any* token is not a
// math token the input is not arithmetic, so ordinary English is never matched.
// The normalised string is then confirmed by the calc parser.

use crate::lexicon::numbers::parse_number_value;
use crate::math::calc;

/// Tokens (in addition to digits and the symbols `+ - * / ^ = ( )`) that count
/// as part of an arithmetic statement. Returns the normalised replacement and
/// what kind of token it is.
enum Norm {
    /// A number literal (already a digit string).
    Number(String),
    /// A binary arithmetic operator symbol.
    Operator(String),
    /// An equality/relation word ("equals", "is", "=").
    Equals,
    /// A token that contributes nothing on its own (e.g. the "by" in
    /// "divided by"), to be skipped.
    Filler,
}

fn classify(word: &str, prev_was_div_or_mul: bool) -> Option<Norm> {
    let w = word.to_lowercase();

    // Pure decimal/integer literal: "2", "2.5", "10".
    if w.parse::<f64>().is_ok() {
        return Some(Norm::Number(w));
    }
    // Number word: "two", "twenty-one".
    if let Some(v) = parse_number_value(&w) {
        return Some(Norm::Number(v.to_string()));
    }

    match w.as_str() {
        "+" | "plus" | "add" => Some(Norm::Operator("+".into())),
        "-" | "minus" | "less" | "subtract" => Some(Norm::Operator("-".into())),
        "*" | "×" | "times" | "multiplied" => Some(Norm::Operator("*".into())),
        "/" | "÷" | "divided" | "over" => Some(Norm::Operator("/".into())),
        "^" => Some(Norm::Operator("^".into())),
        // "by" is filler only right after "divided"/"multiplied".
        "by" if prev_was_div_or_mul => Some(Norm::Filler),
        "=" | "equals" | "equal" | "is" | "are" | "makes" | "make" | "gives" | "yields" => {
            Some(Norm::Equals)
        }
        // A glued chunk like "2+2=4" with no internal spaces.
        _ if is_raw_math_chunk(&w) => Some(Norm::Operator(w)), // treated as raw; flags set by caller
        _ => None,
    }
}

/// A token made entirely of digits and math symbols, containing at least one
/// digit and one operator/equals (so a bare "2" is not a "chunk").
fn is_raw_math_chunk(w: &str) -> bool {
    let allowed = w.chars().all(|c| c.is_ascii_digit() || "+-*/^=.()".contains(c));
    let has_digit = w.chars().any(|c| c.is_ascii_digit());
    let has_symbol = w.chars().any(|c| "+-*/^=".contains(c));
    allowed && has_digit && has_symbol
}

/// Normalise `words` to a symbolic arithmetic string such as "2 + 2 = 4".
/// Returns None when any token is non-arithmetic, the input lacks real
/// arithmetic content (it needs ≥2 operands and an operator or relation), or the
/// normalised string does not parse. This is the shared front end for both the
/// grammar recogniser and the truth checker.
pub fn normalize_arithmetic(words: &[String]) -> Option<String> {
    if words.len() < 2 {
        return None;
    }

    let mut normalized: Vec<String> = Vec::new();
    let mut numbers = 0usize;
    let mut has_operator = false;
    let mut has_equals = false;
    let mut prev_div_or_mul = false;

    for word in words {
        match classify(word, prev_div_or_mul) {
            Some(Norm::Number(n)) => {
                normalized.push(n);
                numbers += 1;
                prev_div_or_mul = false;
            }
            Some(Norm::Operator(op)) => {
                // A raw chunk like "2+2=4" carries its own structure.
                if is_raw_math_chunk(&op) {
                    if op.contains('=') {
                        has_equals = true;
                    }
                    if op.chars().any(|c| "+-*/^".contains(c)) {
                        has_operator = true;
                    }
                    numbers += 1; // it contains operands
                    normalized.push(op);
                    prev_div_or_mul = false;
                } else {
                    has_operator = true;
                    prev_div_or_mul = op == "/" || op == "*";
                    normalized.push(op);
                }
            }
            Some(Norm::Equals) => {
                has_equals = true;
                prev_div_or_mul = false;
                normalized.push("=".into());
            }
            Some(Norm::Filler) => {
                prev_div_or_mul = false;
            }
            None => return None, // a non-math word: not an arithmetic statement
        }
    }

    // Require real arithmetic content, not just a lone number.
    if numbers < 2 || !(has_operator || has_equals) {
        return None;
    }

    let s = normalized.join(" ");
    calc::parse_ok(&s).then_some(s)
}

/// Returns true when `words` form a well-formed arithmetic statement.
pub fn is_arithmetic_statement(words: &[String]) -> bool {
    normalize_arithmetic(words).is_some()
}

/// The truth verdict for an arithmetic *claim* — a statement asserting an
/// equality, like "2 + 2 = 4".
pub struct ArithTruth {
    pub lhs: f64,
    pub rhs: f64,
    pub holds: bool,
}

/// Truth-check an arithmetic statement that grammar validation has already
/// accepted. Returns None when `words` is not a claim (a bare expression with
/// no `=` has no truth value) or cannot be reduced to constants. Callers must
/// only reach this after the validator accepts the statement — the truth stage
/// is gated behind the grammar stage.
pub fn check_arithmetic_truth(words: &[String]) -> Option<ArithTruth> {
    let s = normalize_arithmetic(words)?;
    let (lhs, rhs, holds) = calc::check_equation(&s)?;
    Some(ArithTruth { lhs, rhs, holds })
}

#[cfg(test)]
mod tests {
    use super::{check_arithmetic_truth, is_arithmetic_statement};

    fn ws(s: &str) -> Vec<String> {
        s.split_whitespace().map(|w| w.to_string()).collect()
    }

    #[test]
    fn truth_checks_true_claims() {
        assert!(check_arithmetic_truth(&ws("2 + 2 = 4")).unwrap().holds);
        assert!(check_arithmetic_truth(&ws("two plus two equals four")).unwrap().holds);
        assert!(check_arithmetic_truth(&ws("10 / 2 = 5")).unwrap().holds);
        assert!(check_arithmetic_truth(&ws("3 times three = 9")).unwrap().holds);
    }

    #[test]
    fn truth_flags_false_claims() {
        let v = check_arithmetic_truth(&ws("2 + 2 = 5")).unwrap();
        assert!(!v.holds);
        assert_eq!(v.lhs, 4.0);
        assert_eq!(v.rhs, 5.0);
        assert!(!check_arithmetic_truth(&ws("two plus two equals five")).unwrap().holds);
    }

    #[test]
    fn bare_expressions_have_no_truth_value() {
        // Well-formed arithmetic, but an expression — nothing to judge.
        assert!(is_arithmetic_statement(&ws("2 + 2")));
        assert!(check_arithmetic_truth(&ws("2 + 2")).is_none());
    }

    #[test]
    fn ordinary_english_is_not_a_claim() {
        assert!(check_arithmetic_truth(&ws("the cat is black")).is_none());
    }

    #[test]
    fn recognises_symbol_form() {
        assert!(is_arithmetic_statement(&ws("2 + 2 = 4")));
        assert!(is_arithmetic_statement(&ws("5 - 3 = 2")));
        assert!(is_arithmetic_statement(&ws("4 * 3 = 12")));
        assert!(is_arithmetic_statement(&ws("10 / 2 = 5")));
    }

    #[test]
    fn recognises_word_form() {
        assert!(is_arithmetic_statement(&ws("two plus two equals four")));
        assert!(is_arithmetic_statement(&ws("ten divided by two equals five")));
        assert!(is_arithmetic_statement(&ws("six minus four is two")));
    }

    #[test]
    fn recognises_mixed_form() {
        assert!(is_arithmetic_statement(&ws("2 plus two equals four")));
        assert!(is_arithmetic_statement(&ws("two plus 2 = 4")));
        assert!(is_arithmetic_statement(&ws("3 times three = 9")));
    }

    #[test]
    fn rejects_ordinary_english() {
        assert!(!is_arithmetic_statement(&ws("the cat is black")));
        assert!(!is_arithmetic_statement(&ws("two cats sleep")));
        assert!(!is_arithmetic_statement(&ws("four")));
        assert!(!is_arithmetic_statement(&ws("she runs fast")));
    }
}
