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
use crate::lexicon::numbers::roman;
use crate::math::calc;

/// Try to read `word` as a Roman numeral operand (whole numbers only).
///
/// We require the token to be written in the canonical uppercase form ("VII",
/// "XLII", "N"). This deliberately rejects lowercase, because single Roman
/// letters double as ordinary English words ("i", "x", "c", "d", "m", "l") and
/// as algebra variables; insisting on uppercase keeps "two times x" out of the
/// arithmetic path while still accepting genuine numerals like "VII plus III".
fn parse_roman_operand(word: &str) -> Option<u32> {
    let is_upper_roman = !word.is_empty()
        && word.chars().all(|c| "IVXLCDMN".contains(c));
    if !is_upper_roman {
        return None;
    }
    roman::roman_to_arabic(word)
}

/// Tokens (in addition to digits and the symbols `+ - * / ^ = ( )`) that count
/// as part of an arithmetic statement. Returns the normalised replacement and
/// what kind of token it is.
enum Norm {
    /// A number literal (already a digit string); true when it was a word.
    Number(String, bool),
    /// "(" or ")".
    Paren(&'static str),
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

    // Pure decimal/integer literal: "2", "2.5", "10", "-3". Digits only, so
    // "nan", "inf" and "1e5" (which f64 parses) are not numbers here.
    if is_numeral(&w) {
        return Some(Norm::Number(w, false));
    }
    // Number word: "two", "twenty-one".
    if let Some(v) = parse_number_value(&w) {
        return Some(Norm::Number(v.to_string(), true));
    }
    // Roman numeral operand: "VII", "XLII", "N" (uppercase canonical only).
    if let Some(v) = parse_roman_operand(word) {
        return Some(Norm::Number(v.to_string(), false));
    }

    match w.as_str() {
        "(" => Some(Norm::Paren("(")),
        ")" => Some(Norm::Paren(")")),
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

/// "2", "2.5", "-3": an optional minus, digits, at most one point between
/// digits.
fn is_numeral(w: &str) -> bool {
    let body = w.strip_prefix('-').unwrap_or(w);
    let mut parts = body.split('.');
    let whole = parts.next().unwrap_or("");
    let frac = parts.next();
    parts.next().is_none()
        && !whole.is_empty()
        && whole.chars().all(|c| c.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()))
}

/// A run of number words read as one number: "three hundred" is 300 and
/// "twenty one" 21 (each word was once its own operand, and the calculator
/// multiplied neighbours: "three hundred plus one" restated as "3 100 + 1").
/// Anything that is not how a number is said ("two three", "hundred",
/// "thousand million") is refused rather than guessed.
#[derive(Default)]
struct Spoken {
    total: u64,
    group: u64,
    last: Option<u64>,
    last_scale: Option<u64>,
}

impl Spoken {
    fn add(&mut self, v: u64) -> Option<()> {
        let is_tens = |x: u64| (20..=90).contains(&x) && x % 10 == 0;
        match v {
            100 => {
                if !(1..=99).contains(&self.group) || self.last.is_none_or(|l| l >= 100) {
                    return None;
                }
                self.group *= 100;
            }
            1_000.. => {
                if self.group == 0 || self.last_scale.is_some_and(|s| v >= s) {
                    return None;
                }
                self.total = self.total.checked_add(self.group.checked_mul(v)?)?;
                self.group = 0;
                self.last_scale = Some(v);
            }
            _ => match self.last {
                None => self.group = v,
                Some(l) if is_tens(l) && (1..=9).contains(&v) => self.group += v,
                Some(l) if l >= 100 && (1..=99).contains(&v) => self.group += v,
                _ => return None,
            },
        }
        self.last = Some(v);
        Some(())
    }

    fn value(&self) -> u64 {
        self.total + self.group
    }
}

/// Split typed text into the tokens `normalize_arithmetic` reads, keeping
/// what `split_words` drops: parentheses (without them "(2 + 3) * 4" was
/// worked out as 2 + 3 * 4) and symbols glued to numbers ("2+2", "12*7").
/// A minus is a sign when it opens the text or follows an operator or "(".
/// A final "?" or "." is dropped.
pub fn tokenize_arithmetic(text: &str) -> Vec<String> {
    let text = text.trim().trim_end_matches(['?', '.', '!']);
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let opens_operand = out.last().is_none_or(|t| matches!(t.as_str(), "+" | "-" | "*" | "/" | "^" | "=" | "(" | "×" | "÷"));
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '-' && opens_operand && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_digit() || (chars[i] == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())))
            {
                i += 1;
            }
            out.push(chars[start..i].iter().collect());
        } else if "+-*/^=()×÷".contains(c) {
            out.push(c.to_string());
            i += 1;
        } else if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && (chars[i].is_alphabetic() || (chars[i] == '-' && chars.get(i + 1).is_some_and(|d| d.is_alphabetic()))) {
                i += 1;
            }
            out.push(chars[start..i].iter().collect());
        } else {
            // Anything else ("%", "!", ",") is not arithmetic this reads.
            out.push(c.to_string());
            i += 1;
        }
    }
    out
}

/// The arithmetic in typed text ("what is" already removed), normalised:
/// "(2 + 3) * 4", "twelve times seven" -> "12 * 7". None when it is not
/// arithmetic.
pub fn arithmetic_expression(text: &str) -> Option<String> {
    normalize_arithmetic(&tokenize_arithmetic(text))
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
    // The number words read so far, and whether the last token pushed ends an
    // operand (a number or ")"): two operands side by side are not
    // arithmetic — the calculator would multiply them.
    let mut spoken: Option<Spoken> = None;
    let mut operand_last = false;

    fn push_operand(normalized: &mut Vec<String>, operand_last: &mut bool, n: String) -> Option<()> {
        if *operand_last {
            return None;
        }
        normalized.push(n);
        *operand_last = true;
        Some(())
    }

    for word in words {
        let class = classify(word, prev_div_or_mul)?;
        if !matches!(class, Norm::Number(_, true)) {
            if let Some(run) = spoken.take() {
                push_operand(&mut normalized, &mut operand_last, run.value().to_string())?;
                numbers += 1;
            }
        }
        match class {
            Norm::Number(n, true) => {
                let v: u64 = n.parse().ok()?;
                spoken.get_or_insert_with(Spoken::default).add(v)?;
                prev_div_or_mul = false;
            }
            Norm::Number(n, false) => {
                push_operand(&mut normalized, &mut operand_last, n)?;
                numbers += 1;
                prev_div_or_mul = false;
            }
            Norm::Paren(p) => {
                if p == "(" {
                    if operand_last {
                        return None;
                    }
                    operand_last = false;
                } else {
                    operand_last = true;
                }
                normalized.push(p.to_string());
                prev_div_or_mul = false;
            }
            Norm::Operator(op) => {
                // A raw chunk like "2+2=4" carries its own structure.
                if is_raw_math_chunk(&op) {
                    if op.contains('=') {
                        has_equals = true;
                    }
                    if op.chars().any(|c| "+-*/^".contains(c)) {
                        has_operator = true;
                    }
                    numbers += 1; // it contains operands
                    push_operand(&mut normalized, &mut operand_last, op)?;
                    prev_div_or_mul = false;
                } else {
                    has_operator = true;
                    prev_div_or_mul = op == "/" || op == "*";
                    normalized.push(op);
                    operand_last = false;
                }
            }
            Norm::Equals => {
                has_equals = true;
                prev_div_or_mul = false;
                normalized.push("=".into());
                operand_last = false;
            }
            Norm::Filler => {
                prev_div_or_mul = false;
            }
        }
    }
    if let Some(run) = spoken.take() {
        push_operand(&mut normalized, &mut operand_last, run.value().to_string())?;
        numbers += 1;
    }

    // Require real arithmetic content, not just a lone number.
    if numbers < 2 || !(has_operator || has_equals) {
        return None;
    }

    // As a person writes it: spaces around operators, none inside brackets.
    let mut s = String::new();
    for t in &normalized {
        if !s.is_empty() && !s.ends_with('(') && t != ")" {
            s.push(' ');
        }
        s.push_str(t);
    }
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
    use super::{arithmetic_expression, check_arithmetic_truth, is_arithmetic_statement, tokenize_arithmetic};

    #[test]
    fn parentheses_survive_tokenizing() {
        assert_eq!(arithmetic_expression("(2 + 3) * 4").as_deref(), Some("(2 + 3) * 4"));
        assert_eq!(arithmetic_expression("2+2").as_deref(), Some("2 + 2"));
        assert_eq!(arithmetic_expression("-3 + 5").as_deref(), Some("-3 + 5"));
        assert_eq!(tokenize_arithmetic("5 - -3?"), ["5", "-", "-3"]);
        assert!(check_arithmetic_truth(&tokenize_arithmetic("(2 + 3) * 4 = 20")).unwrap().holds);
    }

    #[test]
    fn spoken_numbers_are_one_operand() {
        assert_eq!(arithmetic_expression("three hundred plus one").as_deref(), Some("300 + 1"));
        assert_eq!(arithmetic_expression("twenty one times two").as_deref(), Some("21 * 2"));
        assert_eq!(arithmetic_expression("twenty-one times two").as_deref(), Some("21 * 2"));
        assert_eq!(
            arithmetic_expression("two thousand five hundred minus one").as_deref(),
            Some("2500 - 1")
        );
        // Not how a number is said: refused, never multiplied.
        for bad in ["two three plus one", "3 100 + 1", "hundred plus one", "thousand million plus one", "2 (3)"] {
            assert_eq!(arithmetic_expression(bad), None, "{bad}");
        }
        // f64 parses these; they are not numbers.
        assert_eq!(arithmetic_expression("nan + 1"), None);
        assert_eq!(arithmetic_expression("inf + 1"), None);
    }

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
    fn recognises_roman_numerals() {
        assert!(is_arithmetic_statement(&ws("VII plus III")));
        assert!(is_arithmetic_statement(&ws("X minus IV = VI")));
        assert!(is_arithmetic_statement(&ws("II times III equals VI")));
        // Mixed Roman, words, and digits in one statement.
        assert!(is_arithmetic_statement(&ws("VII plus 3 equals ten")));
    }

    #[test]
    fn truth_checks_roman_claims() {
        assert!(check_arithmetic_truth(&ws("VII plus III = X")).unwrap().holds);
        assert!(!check_arithmetic_truth(&ws("VII plus III = IX")).unwrap().holds);
        assert!(check_arithmetic_truth(&ws("XII / IV equals III")).unwrap().holds);
        // The zero symbol N participates as a whole number.
        assert!(check_arithmetic_truth(&ws("V minus V = N")).unwrap().holds);
    }

    #[test]
    fn lowercase_roman_letters_are_not_arithmetic() {
        // Lowercase single letters double as English words / algebra variables,
        // so they must not be read as Roman numerals.
        assert!(!is_arithmetic_statement(&ws("x times x")));
        assert!(!is_arithmetic_statement(&ws("i plus i")));
    }

    #[test]
    fn rejects_ordinary_english() {
        assert!(!is_arithmetic_statement(&ws("the cat is black")));
        assert!(!is_arithmetic_statement(&ws("two cats sleep")));
        assert!(!is_arithmetic_statement(&ws("four")));
        assert!(!is_arithmetic_statement(&ws("she runs fast")));
    }
}
