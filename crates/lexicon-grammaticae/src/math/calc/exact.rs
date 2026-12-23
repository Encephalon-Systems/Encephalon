// src/math/calc/exact.rs - Exact evaluation of plain arithmetic.
//
// The f64 evaluator printed digits it did not have: (17 * 19) ^ 5 / 14 came
// back 251121892703.071411 against an exact .071429. Here a value is a
// fraction of checked i64s, every single product and sum is checked (and
// -2^63 refused, so the range is symmetric), and a result that leaves the
// range is "too large" rather than approximate.
//
// Eternity's prolog/aeterna_math.pl runs this algorithm step for step — the
// same order of operations, the same reductions, the same overflow points —
// so the two give the same answer on two Prolog systems and here
// (tests/run.sh, component aeterna_math). Change one, change the other.

use super::ast::Expr;

/// n / d in lowest terms, d > 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio {
    pub n: i64,
    pub d: i64,
}

/// What exact evaluation found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exact {
    Value(Ratio),
    /// A step left the 64-bit range.
    TooLarge,
    /// Not plain arithmetic this evaluates: a variable, a function, a power
    /// that is not a whole number. The caller may use the f64 evaluator.
    NotExact,
}

/// A result of a checked step, refusing -2^63 as the Prolog does.
fn ck(v: Option<i64>) -> Option<i64> {
    v.filter(|&x| x != i64::MIN)
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn ratio(n: i64, d: i64) -> Ratio {
    let g = match gcd(n.abs(), d) {
        0 => 1,
        g => g,
    };
    Ratio { n: n / g, d: d / g }
}

fn add(x: Ratio, y: Ratio) -> Option<Ratio> {
    let a = ck(x.n.checked_mul(y.d))?;
    let b = ck(y.n.checked_mul(x.d))?;
    let n = ck(a.checked_add(b))?;
    let d = ck(x.d.checked_mul(y.d))?;
    Some(ratio(n, d))
}

fn mul(x: Ratio, y: Ratio) -> Option<Ratio> {
    let n = ck(x.n.checked_mul(y.n))?;
    let d = ck(x.d.checked_mul(y.d))?;
    Some(ratio(n, d))
}

/// 1 / x, the sign on the numerator; x is not zero.
fn invert(x: Ratio) -> Option<Ratio> {
    if x.n > 0 {
        Some(Ratio { n: x.d, d: x.n })
    } else {
        Some(Ratio { n: ck(x.d.checked_neg())?, d: ck(x.n.checked_neg())? })
    }
}

fn ipow(b: i64, e: i64) -> Option<i64> {
    let mut p: i64 = 1;
    for _ in 0..e {
        p = ck(p.checked_mul(b))?;
    }
    Some(p)
}

fn pow(b: Ratio, e: i64) -> Exact {
    if e == 0 {
        return Exact::Value(Ratio { n: 1, d: 1 });
    }
    if b.n == 0 && e > 0 {
        return Exact::Value(Ratio { n: 0, d: 1 });
    }
    if b.d == 1 && b.n.abs() == 1 {
        let n = if b.n == 1 || e.rem_euclid(2) == 0 { 1 } else { -1 };
        return Exact::Value(Ratio { n, d: 1 });
    }
    if e < 0 {
        if b.n == 0 {
            return Exact::TooLarge; // a division by zero; callers check first
        }
        return match invert(b) {
            Some(inv) => pow(inv, -e),
            None => Exact::TooLarge,
        };
    }
    if e > 64 {
        return Exact::TooLarge;
    }
    match (ipow(b.n, e), ipow(b.d, e)) {
        (Some(n), Some(d)) => Exact::Value(ratio(n, d)),
        _ => Exact::TooLarge,
    }
}

/// A literal as typed: the parser holds it as an f64, whose shortest
/// rendering is the decimal that was written ("2.50" -> "2.5", "007" -> "7").
fn literal(x: f64) -> Exact {
    let s = format!("{x}");
    let (neg, body) = match s.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, s.as_str()),
    };
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    if whole.is_empty() || !whole.chars().chain(frac.chars()).all(|c| c.is_ascii_digit()) {
        return Exact::NotExact;
    }
    let mut n: i64 = 0;
    for c in whole.chars().chain(frac.chars()) {
        let Some(m) = ck(n.checked_mul(10)) else { return Exact::TooLarge };
        let Some(v) = ck(m.checked_add(c as i64 - '0' as i64)) else { return Exact::TooLarge };
        n = v;
    }
    let Some(d) = ipow(10, frac.len() as i64) else { return Exact::TooLarge };
    Exact::Value(ratio(if neg { -n } else { n }, d))
}

/// The exact value of `e`.
pub fn eval(e: &Expr) -> Exact {
    let fold = |items: &[Expr], step: fn(Ratio, Ratio) -> Option<Ratio>| -> Exact {
        let mut acc: Option<Ratio> = None;
        for t in items {
            let v = match eval(t) {
                Exact::Value(v) => v,
                other => return other,
            };
            acc = Some(match acc {
                None => v,
                Some(a) => match step(a, v) {
                    Some(r) => r,
                    None => return Exact::TooLarge,
                },
            });
        }
        acc.map_or(Exact::NotExact, Exact::Value)
    };
    match e {
        Expr::Num(x) => literal(*x),
        Expr::Add(ts) => fold(ts, add),
        Expr::Mul(fs) => fold(fs, mul),
        Expr::Pow(b, x) => match (eval(b), eval(x)) {
            (Exact::Value(b), Exact::Value(x)) if x.d == 1 => pow(b, x.n),
            (Exact::Value(_), Exact::Value(_)) => Exact::NotExact,
            (Exact::Value(_), other) | (other, _) => other,
        },
        Expr::Var(_) | Expr::Func(..) => Exact::NotExact,
    }
}

/// Zero to a negative power anywhere in `e` (a division is `b ^ -1`), by
/// the exact values of the parts that have one.
pub fn divides_by_zero(e: &Expr) -> bool {
    let worth = |x: &Expr| match eval(x) {
        Exact::Value(v) => Some(v),
        _ => None,
    };
    match e {
        Expr::Pow(b, x) => {
            (worth(b).is_some_and(|v| v.n == 0) && worth(x).is_some_and(|v| v.n < 0))
                || divides_by_zero(b)
                || divides_by_zero(x)
        }
        Expr::Add(ts) | Expr::Mul(ts) => ts.iter().any(divides_by_zero),
        Expr::Func(_, a) => divides_by_zero(a),
        Expr::Num(_) | Expr::Var(_) => false,
    }
}

/// Below `EXACT_LIMIT` (1e15).
pub fn answerable(r: Ratio) -> bool {
    r.n.abs() / r.d < 1_000_000_000_000_000
}

/// |x - y| < 1e-9, as the f64 claim check compares; None past the range.
pub fn close(x: Ratio, y: Ratio) -> Option<bool> {
    let a = ck(x.n.checked_mul(y.d))?;
    let b = ck(y.n.checked_mul(x.d))?;
    let diff = ck(a.checked_sub(b))?.abs();
    let den = ck(x.d.checked_mul(y.d))?;
    let scaled = ck(diff.checked_mul(1_000_000_000))?;
    Some(scaled < den)
}

/// `fmt_num` for an exact value: a whole number as digits, anything else to
/// six decimals, rounded half to even, trailing zeros dropped, no "-0".
/// None when the scaling leaves the range.
pub fn format(r: Ratio) -> Option<String> {
    if r.d == 1 {
        return Some(r.n.to_string());
    }
    let a = r.n.abs();
    let (i0, rm) = (a / r.d, a % r.d);
    let s = ck(rm.checked_mul(1_000_000))?;
    let (f0, r2) = (s / r.d, s % r.d);
    let twice = ck(r2.checked_mul(2))?;
    let f1 = if twice > r.d || (twice == r.d && f0 % 2 == 1) { f0 + 1 } else { f0 };
    let (i, f) = if f1 == 1_000_000 { (i0 + 1, 0) } else { (i0, f1) };
    let mut body = i.to_string();
    if f != 0 {
        let frac = format!("{f:06}");
        body.push('.');
        body.push_str(frac.trim_end_matches('0'));
    }
    Some(if r.n < 0 && (i != 0 || f != 0) { format!("-{body}") } else { body })
}
