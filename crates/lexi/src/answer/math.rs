// answer/math.rs - Arithmetic and algebra answers, via the calc engine.

use lexicon_grammaticae::math::{arithmetic_expression, calc, check_arithmetic_truth, tokenize_arithmetic};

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
            // "Is 2 + 2 = 4?" — a claim asked about. Without these the word
            // reached the solver as the unknown and came back "is = 1".
            "is",
            "does",
        ],
    )
    .trim();

    // Equations (contain '='): truth-check a numeric claim, or solve for a
    // variable. Handled first so "what is a + 2 = 4" never leaks to the
    // definitional path (which would read "4" as element four).
    if candidate.contains('=') {
        return try_equation(candidate);
    }

    // Plain arithmetic in symbols, number words or both, normalised to how a
    // person writes it ("twelve times seven" -> "12 * 7", "2+2" -> "2 + 2")
    // and evaluated AS WRITTEN. Once recognised it is answered here or
    // refused here: the CAS below simplifies first, and simplification made
    // "10 / 0" equal 0.
    if let Some(expr) = arithmetic_expression(candidate) {
        // A claim in words ("two plus two equals four") has no '=' until it
        // is normalised; it is judged, not evaluated.
        if expr.contains('=') {
            return try_equation(&expr);
        }
        match calc::evaluate_exact(&expr) {
            Ok(calc::Exact::Value(r)) => {
                return Some(match calc::format_exact(r) {
                    Some(v) => format!("{expr} = {v}"),
                    None => format!("{expr} is too large for me to work out exactly."),
                })
            }
            Ok(calc::Exact::TooLarge) => return Some(format!("{expr} is too large for me to work out exactly.")),
            Err(e) if e == calc::DIVISION_BY_ZERO => {
                return Some(format!("{expr} has no value: nothing can be divided by zero."))
            }
            // Not exact (a power that is not a whole number): the f64 route.
            _ => {}
        }
        return Some(match calc::evaluate_number(&expr) {
            Ok(v) => format!("{} = {}", expr, calc::fmt_num(v)),
            Err(e) if e == calc::DIVISION_BY_ZERO => format!("{expr} has no value: nothing can be divided by zero."),
            Err(e) if e == calc::TOO_LARGE => format!("{expr} is too large for me to work out exactly."),
            Err(_) => format!("{expr} has no real value."),
        });
    }

    // Plain arithmetic the normaliser REFUSED ("3 100 + 1", two numbers side
    // by side) is not handed to the CAS, which would multiply them.
    let toks = tokenize_arithmetic(candidate);
    let plain = |t: &String| {
        t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') || "+-*/^()".contains(t.as_str())
    };
    if !toks.is_empty() && toks.iter().all(plain) {
        return None;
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
    // The tokens keep parentheses: "(2 + 3) * 4 = 20" is true.
    // Exactly where it can be; f64 for what only that handles.
    if let Some(expr) = lexicon_grammaticae::math::normalize_arithmetic(&tokenize_arithmetic(candidate)) {
        match calc::judge_exact(&expr) {
            Some(Ok((l, r, holds))) => {
                return Some(if holds {
                    format!("Yes, {} is correct.", candidate)
                } else {
                    format!("No — {l} ≠ {r}, so that's not correct.")
                })
            }
            Some(Err(())) => {}
            None => return None,
        }
    }
    if let Some(truth) = check_arithmetic_truth(&tokenize_arithmetic(candidate)) {
        return Some(if truth.holds {
            format!("Yes, {} is correct.", candidate)
        } else {
            format!("No — {} ≠ {}, so that's not correct.", calc::fmt_num(truth.lhs), calc::fmt_num(truth.rhs))
        });
    }

    // Otherwise an equation to solve for its variable ("a + 2 = 4" -> "a = 2").
    // The unknown is one letter: a word is never solved for.
    let one_letter_unknowns =
        candidate.split(|c: char| !c.is_ascii_alphabetic()).all(|w| w.len() <= 1);
    if one_letter_unknowns && candidate.chars().any(|c| c.is_ascii_alphabetic()) {
        if let Ok(result) = calc::evaluate(&format!("solve {}", candidate)) {
            if !result.is_empty() && result != "no solution" {
                return Some(result);
            }
        }
    }
    None
}
