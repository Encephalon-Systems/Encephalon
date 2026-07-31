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
mod integrate;
mod limit;
mod parser;
mod series;
mod simplify;
mod solve;

pub use ast::Expr;

pub use ast::fmt_num;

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
    let l = eval::eval_const(&lhs).ok()?;
    let r = eval::eval_const(&rhs).ok()?;
    Some((l, r, (l - r).abs() < 1e-9))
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

    let (cmd, rest) = split_first_word(input);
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

fn do_default(input: &str) -> Result<String, String> {
    let e = parser::parse(input)?;
    let s = simplify::simplify(&e);
    // If nothing but built-in constants remains, give a number.
    let free: Vec<String> = s
        .variables()
        .into_iter()
        .filter(|v| v != "pi" && v != "e" && v != "tau")
        .collect();
    if free.is_empty() {
        Ok(fmt_num(eval::eval_const(&s)?))
    } else {
        Ok(s.to_string())
    }
}

fn do_diff(expr_src: &str, var: Option<&str>) -> Result<String, String> {
    let e = parser::parse(expr_src)?;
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
    let e = parser::parse(&expr_src)?;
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
