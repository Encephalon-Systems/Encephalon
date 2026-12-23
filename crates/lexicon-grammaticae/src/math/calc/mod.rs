// src/math/calc/mod.rs - The algebraic calculator + calculus engine.
//
// `evaluate` is the single entry point used by the REPL. It reads a leading
// command word (diff, integrate, solve, lim, taylor, expand, simplify, ...) and
// dispatches; with no command word it simplifies / evaluates the expression.
//
// Examples:
//   2*(3+4)              -> 14
//   x + 2x + 1           -> 3*x + 1
//   solve 2x + 3 = 7     -> x = 2
//   d/dx x^2             -> 2*x
//   diff x*sin(x)        -> sin(x) + x*cos(x)
//   integrate x^2        -> x^3/3 + C
//   integrate x^2 from 0 to 1   -> 0.333333
//   lim x->0 sin(x)/x    -> 1
//   taylor exp(x)        -> 1 + x + x^2/2 + x^3/6 + ...

mod ast;
mod diff;
mod eval;
mod exact;
mod integrate;
mod limit;
mod parser;
mod series;
mod simplify;
mod solve;

pub use ast::Expr;

pub use ast::fmt_num;
pub use exact::{Exact, Ratio};

/// True when `src` parses as a well-formed arithmetic expression or equation
/// (e.g. "2 + 2 = 4"). Used by the validator's arithmetic recogniser.
pub fn parse_ok(src: &str) -> bool {
    parser::parse_equation(src).is_ok()
}

/// Evaluate both sides of a fully-numeric equation and report whether they are
/// (numerically) equal: `(lhs, rhs, lhs ≈ rhs)`. Returns None when `src` is not
/// an equation or either side still has free variables (so it is a question to
/// solve, not a claim to judge). This is the truth-checking primitive.
pub fn check_equation(src: &str) -> Option<(f64, f64, bool)> {
    // No relation means there is nothing to judge true or false (a bare
    // expression parses as "expr = 0", which we must not treat as a claim).
    if !src.contains('=') {
        return None;
    }
    let (lhs, rhs) = parser::parse_equation(src).ok()?;
    if divides_by_zero(&lhs) || divides_by_zero(&rhs) {
        return None;
    }
    let l = eval::eval_const(&lhs).ok()?;
    let r = eval::eval_const(&rhs).ok()?;
    // "10 / 0 = 5" is not false, it has no value: no verdict at all.
    if !answerable(l) || !answerable(r) {
        return None;
    }
    Some((l, r, (l - r).abs() < 1e-9))
}

/// Past this magnitude an f64 no longer holds every whole number, and
/// `fmt_num` stops printing integers: 9999999999 * 9999999999 came back as
/// 99999999980000002048. A calculation is answered only below it.
pub const EXACT_LIMIT: f64 = 1e15;

/// `evaluate_number`'s error for an expression that divides by zero
/// anywhere, even where the whole stays finite ("1 / (1 / 0)" is 1/inf = 0).
pub const DIVISION_BY_ZERO: &str = "division by zero";

/// A zero raised to a negative power anywhere in `e`: a division is stored
/// as `b ^ -1`, so this is every division by zero, and "0 ^ -1" too.
fn divides_by_zero(e: &Expr) -> bool {
    match e {
        Expr::Pow(b, x) => {
            let zero_base = eval::eval_const(b).is_ok_and(|v| v == 0.0);
            let negative = eval::eval_const(x).is_ok_and(|v| v < 0.0);
            (zero_base && negative) || divides_by_zero(b) || divides_by_zero(x)
        }
        Expr::Add(ts) | Expr::Mul(ts) => ts.iter().any(divides_by_zero),
        Expr::Func(_, a) => divides_by_zero(a),
        Expr::Num(_) | Expr::Var(_) => false,
    }
}

/// `evaluate_number`'s error for a value that is not a real number
/// ("(-8) ^ 0.5", "0 / 0").
pub const NO_REAL_VALUE: &str = "no real value";
/// `evaluate_number`'s error for a value that is infinite or not below
/// `EXACT_LIMIT`.
pub const TOO_LARGE: &str = "too large to state exactly";

/// A value worth stating: finite and below `EXACT_LIMIT`.
fn answerable(x: f64) -> bool {
    x.is_finite() && x.abs() < EXACT_LIMIT
}

/// What a plain sum ("(2 + 3) * 4", "7 / 2") is worth, EXACTLY (see
/// exact.rs): `Ok(Exact::Value)`, `TooLarge`, or `NotExact` for what only
/// the f64 evaluator handles (a power that is not a whole number). `Err`
/// for a division by zero, or text that is not a plain expression.
pub fn evaluate_exact(src: &str) -> Result<Exact, String> {
    let e = parse_expr(src)?;
    if !e.variables().is_empty() {
        return Err("not a plain number".to_string());
    }
    if exact::divides_by_zero(&e) {
        return Err(DIVISION_BY_ZERO.to_string());
    }
    Ok(exact::eval(&e))
}

/// An exact value as `fmt_num` would print it, when it is below
/// `EXACT_LIMIT` and printable without leaving the 64-bit range.
pub fn format_exact(r: Ratio) -> Option<String> {
    exact::answerable(r).then(|| exact::format(r)).flatten()
}

/// The verdict on a numeric claim ("2 + 2 = 4"), exactly: `Some(Ok((lhs,
/// rhs, holds)))`, formatted; `Some(Err(()))` when a side is not exact
/// (the caller may use `check_equation`); None when it has no verdict (a
/// division by zero, a side too large, or not a claim).
#[allow(clippy::type_complexity)]
pub fn judge_exact(src: &str) -> Option<Result<(String, String, bool), ()>> {
    if !src.contains('=') {
        return None;
    }
    let (lhs, rhs) = parser::parse_equation(src).ok()?;
    if !lhs.variables().is_empty() || !rhs.variables().is_empty() {
        return None;
    }
    if exact::divides_by_zero(&lhs) || exact::divides_by_zero(&rhs) {
        return None;
    }
    let (l, r) = match (exact::eval(&lhs), exact::eval(&rhs)) {
        (Exact::Value(l), Exact::Value(r)) => (l, r),
        (Exact::NotExact, _) | (_, Exact::NotExact) => return Some(Err(())),
        _ => return None,
    };
    if !exact::answerable(l) || !exact::answerable(r) {
        return None;
    }
    let holds = exact::close(l, r)?;
    Some(Ok((exact::format(l)?, exact::format(r)?, holds)))
}

/// The value of a plain numeric expression ("2 + 3 * 4", "(2 + 3) * 4",
/// "7 / 2"), evaluated as written — NOT simplified first, because
/// simplification rewrites 0^-1 to 0 and "10 / 0" answered 0. An error when
/// the expression has a free variable or a word, or its value is not finite
/// or not below `EXACT_LIMIT`.
pub fn evaluate_number(src: &str) -> Result<f64, String> {
    let e = parse_expr(src)?;
    if e.variables().into_iter().any(|v| !matches!(v.as_str(), "pi" | "e" | "tau")) {
        return Err("not a plain number".to_string());
    }
    if divides_by_zero(&e) {
        return Err(DIVISION_BY_ZERO.to_string());
    }
    let x = eval::eval_const(&e)?;
    if x.is_nan() {
        return Err(NO_REAL_VALUE.to_string());
    }
    if !answerable(x) {
        // Infinite or past EXACT_LIMIT; a division by zero is infinite too,
        // and a caller that cares tells the two apart from the expression.
        return Err(TOO_LARGE.to_string());
    }
    Ok(x)
}

/// Does `input` OPEN with something this engine is asked to do — a command word
/// (`diff`, `solve`, `integrate`, …) or a function named in English ("square
/// root of")?
///
/// Exported so a natural-language front end can decide whether to hand a phrase
/// to the CAS without keeping its own copy of the command table. It answers a
/// question about SHAPE, not about whether the expression is well-formed;
/// `evaluate` still has to succeed.
pub fn is_math_request(input: &str) -> bool {
    let input = strip_article(input.trim());
    as_english_call(input).is_some() || is_command(&split_command(input).0.to_lowercase())
}

/// Evaluate a calculator command and return a human-readable result string.
pub fn evaluate(input: &str) -> Result<String, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("empty input".to_string());
    }

    // d/dx style differentiation prefix.
    if let Some((var, expr)) = strip_leading_ddvar(input) {
        return do_diff(&expr, Some(&var));
    }

    // "THE derivative of x^2" — an article in front of the command word. The
    // article is dropped only when a command follows it, so a bare `the` can
    // never turn an ordinary expression into a command.
    let input = strip_article(input);

    // "the square root of 16" — a function spelled out in English. Rewritten to
    // a call rather than added to the command table, because it is an operand
    // in a larger expression, not an instruction.
    if let Some(call) = as_english_call(input) {
        return evaluate(&call);
    }

    let (cmd, rest) = split_command(input);
    // "the derivative OF x^2". Without this the filler word parses as a
    // variable — `of * x^2` — and differentiating that with respect to `of`
    // returns `x^2`, a confidently WRONG answer rather than an error. Anything
    // consulting calc as an oracle would repeat it verbatim.
    let rest = strip_of(rest);
    match cmd.to_lowercase().as_str() {
        "diff" | "derivative" | "differentiate" => {
            let (expr, var) = split_wrt(rest);
            do_diff(&expr, var.as_deref())
        }
        "integrate" | "int" | "integral" => do_integrate(rest),
        "solve" => do_solve(rest),
        "lim" | "limit" => do_limit(rest),
        "taylor" | "maclaurin" | "series" => do_taylor(rest),
        "expand" => {
            let e = parser::parse(rest)?;
            Ok(simplify::expand(&e).to_string())
        }
        "simplify" => {
            let e = parser::parse(rest)?;
            Ok(simplify::simplify(&e).to_string())
        }
        "eval" | "evaluate" => {
            let e = parser::parse(rest)?;
            Ok(fmt_num(eval::eval_const(&e)?))
        }
        _ => do_default(input),
    }
}

/// Parse an expression written by a PERSON, rejecting English words.
///
/// The parser is happy to read any letter run as a symbol and multiply the
/// results together, so "the derivative of x^2" once evaluated to
/// `derivative*of*the*x^2` and "derivative of the x^2" differentiated
/// `the * x^2` and answered `x^2` — a confident wrong answer in both cases.
/// Every variable this engine's own tests use is a single letter, so refusing
/// multi-letter symbols costs nothing and turns junk into an error.
///
/// It matters most to a caller treating calc as an ORACLE: `lexi_test` prints a
/// computed answer INSTEAD of asking its language model, so a wrong answer here
/// displaces the only thing that could have corrected it.
fn parse_expr(src: &str) -> Result<ast::Expr, String> {
    let e = parser::parse(src)?;
    if let Some(word) = e
        .variables()
        .into_iter()
        .find(|v| v.chars().count() > 1 && !matches!(v.as_str(), "pi" | "tau"))
    {
        return Err(format!("{word:?} is a word, not a variable"));
    }
    Ok(e)
}

fn do_default(input: &str) -> Result<String, String> {
    let e = parse_expr(input)?;
    let s = simplify::simplify(&e);
    // If nothing but built-in constants remains, give a number.
    let free: Vec<String> = s
        .variables()
        .into_iter()
        .filter(|v| v != "pi" && v != "e" && v != "tau")
        .collect();
    if free.is_empty() {
        return Ok(fmt_num(eval::eval_const(&s)?));
    }
    Ok(s.to_string())
}

fn do_diff(expr_src: &str, var: Option<&str>) -> Result<String, String> {
    let e = parse_expr(expr_src)?;
    let var = var.map(|s| s.to_string()).unwrap_or_else(|| detect_var(&e));
    Ok(diff::differentiate(&e, &var).to_string())
}

fn do_integrate(rest: &str) -> Result<String, String> {
    // Optional bounds:  ... from <a> to <b>
    let (body, bounds) = match split_kw(rest, " from ") {
        Some((b, range)) => {
            let (a_src, b_src) = split_kw(range, " to ")
                .ok_or("expected 'to' after 'from' in definite integral")?;
            let a = eval::eval_const(&parser::parse(a_src)?)?;
            let bb = eval::eval_const(&parser::parse(b_src)?)?;
            (b.to_string(), Some((a, bb)))
        }
        None => (rest.to_string(), None),
    };

    // Strip a trailing integration token like "dx" / "dt".
    let (expr_src, dvar) = strip_dvar(&body);
    let e = parse_expr(&expr_src)?;
    let var = dvar.unwrap_or_else(|| detect_var(&e));

    match bounds {
        Some((a, b)) => {
            let v = integrate::definite(&e, &var, a, b)?;
            Ok(fmt_num(v))
        }
        None => {
            let anti = integrate::integrate(&e, &var)?;
            Ok(format!("{} + C", anti))
        }
    }
}

fn do_solve(rest: &str) -> Result<String, String> {
    let (eq_src, var) = split_kw(rest, " for ")
        .map(|(eq, v)| (eq.to_string(), Some(v.trim().to_string())))
        .unwrap_or_else(|| (rest.to_string(), None));

    let (lhs, rhs) = parser::parse_equation(&eq_src)?;
    let sol = solve::solve(&lhs, &rhs, var.as_deref())?;

    if let Some(note) = sol.note {
        if sol.roots.is_empty() {
            return Ok(note);
        }
        let body = sol
            .roots
            .iter()
            .map(|r| format!("{} = {}", sol.var, r))
            .collect::<Vec<_>>()
            .join(",  ");
        return Ok(format!("{}   ({})", body, note));
    }
    if sol.roots.is_empty() {
        return Ok("no solution".to_string());
    }
    Ok(sol
        .roots
        .iter()
        .map(|r| format!("{} = {}", sol.var, r))
        .collect::<Vec<_>>()
        .join(",  "))
}

fn do_limit(rest: &str) -> Result<String, String> {
    // Form:  <var> -> <point> [of] <expr>
    let arrow = rest
        .find("->")
        .ok_or("limit syntax: lim <var>-><point> <expr>")?;
    let var = rest[..arrow].trim().to_string();
    if var.is_empty() {
        return Err("missing variable before '->'".to_string());
    }
    let after = rest[arrow + 2..].trim_start();
    let (point_src, expr_src) = split_first_word(after);
    let expr_src = expr_src.trim().trim_start_matches("of ").trim();
    if expr_src.is_empty() {
        return Err("missing expression in limit".to_string());
    }
    let e = parser::parse(expr_src)?;

    let point = parse_point(point_src)?;
    let v = limit::limit(&e, &var, point)?;
    Ok(fmt_num(v))
}

fn do_taylor(rest: &str) -> Result<String, String> {
    // Optional trailing modifiers:  ... at <a>   ... order <n> / to <n>
    let mut body = rest.to_string();
    let mut center = 0.0_f64;
    let mut order = 6usize;

    if let Some((b, n)) = split_kw(&body, " order ").or_else(|| split_kw(&body, " to ")) {
        order = n.trim().parse().map_err(|_| "invalid order".to_string())?;
        body = b.to_string();
    }
    if let Some((b, a)) = split_kw(&body, " at ").or_else(|| split_kw(&body, " around ")) {
        center = eval::eval_const(&parser::parse(a)?)?;
        body = b.to_string();
    }

    let e = parser::parse(body.trim())?;
    let var = detect_var(&e);
    let series = series::taylor(&e, &var, center, order)?;
    Ok(series.to_string())
}

// ---- small text/parse helpers ----------------------------------------------

/// The command words `evaluate` dispatches on.
fn is_command(word: &str) -> bool {
    matches!(
        word,
        "diff"
            | "derivative"
            | "differentiate"
            | "integrate"
            | "int"
            | "integral"
            | "solve"
            | "lim"
            | "limit"
            | "taylor"
            | "maclaurin"
            | "series"
            | "expand"
            | "simplify"
            | "eval"
            | "evaluate"
    )
}

/// Split a command off the front, accepting both `diff x^2` and `diff(x^2)`.
///
/// The paren spelling used to fall through to `do_default`, where implicit
/// multiplication turned it into `diff * x^2` — again silently wrong rather
/// than an error. The paren split is gated on the prefix being a KNOWN command
/// so that `sin(x)` and `f(x)` stay ordinary expressions.
fn split_command(input: &str) -> (&str, &str) {
    let (word, rest) = split_first_word(input);
    if is_command(&word.to_lowercase()) {
        return (word, rest);
    }
    let head_len = input
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(input.len());
    let head = &input[..head_len];
    if input[head_len..].starts_with('(') && is_command(&head.to_lowercase()) {
        return (head, strip_wrapping_parens(&input[head_len..]));
    }
    (word, rest)
}

/// Drop one balanced pair of parentheses that wraps the WHOLE string.
///
/// `solve(x + 3 = 7)` otherwise hands `(x + 3 = 7)` to the equation parser,
/// which meets `=` inside a group and fails. The balance check is what keeps
/// `(x+1)*(x+2)` — where the first `(` does not match the last `)` — intact.
fn strip_wrapping_parens(s: &str) -> &str {
    let t = s.trim();
    if !t.starts_with('(') || !t.ends_with(')') {
        return s;
    }
    let mut depth = 0usize;
    for (i, c) in t.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                // Closed the opening paren before the end: not a wrapper.
                if depth == 0 && i + 1 < t.len() {
                    return s;
                }
            }
            _ => {}
        }
    }
    &t[1..t.len() - 1]
}

/// Drop the `of` in "derivative of x^2" / "integral of x dx".
fn strip_of(rest: &str) -> &str {
    rest.strip_prefix("of ").map(str::trim_start).unwrap_or(rest)
}

/// Rewrite a function named in English to a call: "square root of 16" ->
/// "sqrt(16)". Returns None when `input` does not open with such a phrase.
///
/// The whole remainder becomes the argument, so "the square root of 16 + 9"
/// reads as sqrt(25) — which is how the English scopes.
fn as_english_call(input: &str) -> Option<String> {
    // Only functions `eval` actually knows. A phrase mapped to a name the
    // evaluator cannot apply would parse and then fail deeper in, with a worse
    // message than not recognising the phrase at all.
    const NAMED: [(&str, &str); 3] = [
        ("square root of ", "sqrt"),
        ("absolute value of ", "abs"),
        ("natural log of ", "ln"),
    ];
    let lower = input.to_lowercase();
    // "15% of 80" / "50 percent of 30" — a percentage OF something is a
    // product with the rate over a hundred. The rate must be a plain number,
    // so "x% of y" and prose are left for the parser to refuse.
    for marker in ["% of ", " percent of ", " per cent of "] {
        if let Some((rate, rest)) = lower.split_once(marker) {
            let rate = rate.trim();
            let rest = rest.trim();
            if !rest.is_empty()
                && !rate.is_empty()
                && rate.chars().all(|c| c.is_ascii_digit() || c == '.')
            {
                return Some(format!("({rate}/100)*({rest})"));
            }
        }
    }
    for (phrase, func) in NAMED {
        if let Some(rest) = lower.strip_prefix(phrase) {
            let rest = rest.trim();
            if rest.is_empty() {
                return None;
            }
            return Some(format!("{func}({rest})"));
        }
    }
    None
}

/// Drop a leading article when — and only when — a command word follows it.
///
/// Unconditional stripping would be wrong: `the` is a perfectly good variable
/// name to the parser, and silently deleting it from an expression would change
/// the expression. Gated on the next word, it can only ever help.
fn strip_article(input: &str) -> &str {
    for a in ["the ", "The ", "a ", "A ", "an ", "An "] {
        if let Some(rest) = input.strip_prefix(a) {
            let rest = rest.trim_start();
            if is_command(&split_first_word(rest).0.to_lowercase())
                || as_english_call(rest).is_some()
            {
                return rest;
            }
        }
    }
    input
}

fn split_first_word(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    match s.find(char::is_whitespace) {
        Some(i) => (&s[..i], s[i..].trim_start()),
        None => (s, ""),
    }
}

/// Split on the first occurrence of a keyword like " for " / " from ".
fn split_kw<'a>(s: &'a str, kw: &str) -> Option<(&'a str, &'a str)> {
    s.find(kw).map(|i| (&s[..i], &s[i + kw.len()..]))
}

/// Split an expression from a trailing "wrt <var>" / "with respect to <var>".
fn split_wrt(s: &str) -> (String, Option<String>) {
    for kw in [" with respect to ", " wrt ", " d"] {
        if let Some((expr, v)) = split_kw(s, kw) {
            let v = v.trim();
            if !v.is_empty() && v.chars().all(|c| c.is_alphabetic()) {
                return (expr.trim().to_string(), Some(v.to_string()));
            }
        }
    }
    (s.trim().to_string(), None)
}

/// Recognise a leading `d/dx` (or `d/dt`, ...) prefix.
fn strip_leading_ddvar(s: &str) -> Option<(String, String)> {
    let s = s.trim_start();
    let rest = s.strip_prefix("d/d")?;
    let var: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
    if var.is_empty() {
        return None;
    }
    let expr = rest[var.len()..].trim().to_string();
    if expr.is_empty() {
        return None;
    }
    Some((var, expr))
}

/// Strip a trailing integration differential like "dx" and report the variable.
fn strip_dvar(s: &str) -> (String, Option<String>) {
    let t = s.trim_end();
    if let Some(i) = t.rfind(" d") {
        let tail = &t[i + 2..];
        if !tail.is_empty() && tail.chars().all(|c| c.is_alphabetic()) {
            return (t[..i].trim().to_string(), Some(tail.to_string()));
        }
    }
    (t.to_string(), None)
}

fn parse_point(src: &str) -> Result<limit::Point, String> {
    let lower = src.to_lowercase();
    match lower.as_str() {
        "inf" | "infinity" | "+inf" | "oo" => Ok(limit::Point::PosInf),
        "-inf" | "-infinity" | "-oo" => Ok(limit::Point::NegInf),
        _ => {
            let e = parser::parse(src)?;
            Ok(limit::Point::Finite(eval::eval_const(&e)?))
        }
    }
}

/// Pick the variable to operate on: the single free variable if there is one,
/// otherwise default to "x".
fn detect_var(e: &Expr) -> String {
    let free: Vec<String> = e
        .variables()
        .into_iter()
        .filter(|v| v != "pi" && v != "e" && v != "tau")
        .collect();
    free.into_iter().next().unwrap_or_else(|| "x".to_string())
}

#[cfg(test)]
mod tests;
