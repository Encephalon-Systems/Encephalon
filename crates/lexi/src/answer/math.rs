// answer/math.rs - Arithmetic and algebra answers, via the calc engine.

use lexicon_grammaticae::math::{calc, check_arithmetic_truth, normalize_arithmetic};
use lexicon_grammaticae::utils::split_words;

use super::text::strip_prefix_any;

/// Answer an arithmetic/algebra query, or None when `lower` isn't one.
///
/// Handles natural-language ("twelve times seven"), mixed ("what is 12 * 7"),
/// bare symbolic ("2^10", "sqrt(144)"), equality claims ("2 + 2 = 4"), and
/// equations to solve ("a + 2 = 4").
pub fn try_math(lower: &str) -> Option<String> {
    // "If x + 5 = 12, what is x?" — the condition FIRST, the mirror of the
    // "what is x if …" split in `try_equation`.
    if let Some(rest) = lower.strip_prefix("if ") {
        let split = rest.split_once(", what is ").or_else(|| rest.split_once(" what is "));
        if let Some((cond, _asked)) = split.filter(|(c, _)| c.contains('=')) {
            return try_equation(cond.trim());
        }
    }
    let candidate = strip_prefix_any(
        lower,
        &[
            "what is the value of",
            "what is",
            "what's",
            "whats",
            "how much is",
            "how much",
            "calculate",
            "compute",
            "evaluate",
            "solve",
        ],
    )
    .trim();

    // Equations (contain '='): truth-check a numeric claim, or solve for a
    // variable. Handled first so "what is a + 2 = 4" never leaks to the
    // definitional path (which would read "4" as element four).
    if candidate.contains('=') {
        return try_equation(candidate);
    }

    // Natural-language or mixed arithmetic: normalise to a canonical expression
    // ("twelve times seven" -> "12 * 7"), then evaluate it.
    let words = split_words(candidate);
    if let Some(expr) = normalize_arithmetic(&words) {
        if let Ok(result) = calc::evaluate(&expr) {
            return Some(format!("{} = {}", expr, result));
        }
    }

    // A bare symbolic expression: require at least one operator and one digit so
    // ordinary prose never reaches the CAS. A phrase the CAS recognises by shape
    // ("square root of 16", "solve …") is admitted on that basis instead —
    // it has no operator character at all, and without this it fell through to
    // the definitional path, where the trailing 16 came back as element 16.
    let has_operator = candidate.chars().any(|c| "+-*/^%!()".contains(c));
    let has_digit = candidate.chars().any(|c| c.is_ascii_digit());
    if (has_operator || calc::is_math_request(candidate)) && has_digit {
        if let Ok(result) = calc::evaluate(candidate) {
            let normalized = candidate.replace(' ', "");
            if !result.is_empty() && result != normalized {
                return Some(format!("{} = {}", candidate, result));
            }
        }
    }
    None
}

/// Answer an equation `candidate` (already known to contain '='): a numeric
/// equality is verified, an equation with a variable is solved.
fn try_equation(candidate: &str) -> Option<String> {
    // "x if x + 3 = 7" — the asked-for unknown restated in front of the
    // condition. Everything before "if" is the question, everything after is
    // the equation; keeping the lot made `solve` fail and the whole phrase fell
    // through to the definitional path, where the trailing 7 came back as
    // element 7.
    let candidate = match candidate.split_once(" if ") {
        Some((_, cond)) if cond.contains('=') => cond.trim(),
        _ => candidate,
    };

    // Pure-numeric equality ("2 + 2 = 4") -> truth verdict. Returns None when
    // the claim can't be reduced to constants (i.e. it has a free variable).
    let words = split_words(candidate);
    if let Some(truth) = check_arithmetic_truth(&words) {
        return Some(if truth.holds {
            format!("Yes, {} is correct.", candidate)
        } else {
            format!("No — {} ≠ {}, so that's not correct.", num(truth.lhs), num(truth.rhs))
        });
    }

    // Otherwise an equation to solve for its variable ("a + 2 = 4" -> "a = 2").
    if candidate.chars().any(|c| c.is_ascii_alphabetic()) {
        if let Ok(result) = calc::evaluate(&format!("solve {}", candidate)) {
            if !result.is_empty() && result != "no solution" {
                return Some(result);
            }
        }
    }
    None
}

/// Format an `f64` without a trailing ".0" for whole values.
fn num(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        format!("{}", x)
    }
}
