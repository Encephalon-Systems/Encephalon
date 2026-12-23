// src/math/calc/ast.rs - Expression tree for the symbolic algebra / calculus engine.
//
// The tree is deliberately "canonical-friendly": subtraction and division are
// not represented directly. Instead:
//   a - b   ==>  Add([a, Mul([Num(-1), b])])
//   a / b   ==>  Mul([a, Pow(b, Num(-1))])
//   -a      ==>  Mul([Num(-1), a])
// Addition and multiplication are n-ary so that `simplify` can flatten nested
// sums/products and collect like terms in one pass.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Var(String),
    Add(Vec<Expr>),
    Mul(Vec<Expr>),
    /// base ^ exponent
    Pow(Box<Expr>, Box<Expr>),
    /// named unary function: sin, cos, tan, ln, exp, sqrt, ...
    Func(String, Box<Expr>),
}

impl Expr {
    // ---- constructors -------------------------------------------------------

    pub fn num(x: f64) -> Expr {
        Expr::Num(x)
    }

    pub fn int(n: i64) -> Expr {
        Expr::Num(n as f64)
    }

    pub fn var(name: &str) -> Expr {
        Expr::Var(name.to_string())
    }

    pub fn add(terms: Vec<Expr>) -> Expr {
        Expr::Add(terms)
    }

    pub fn mul(factors: Vec<Expr>) -> Expr {
        Expr::Mul(factors)
    }

    pub fn pow(base: Expr, exp: Expr) -> Expr {
        Expr::Pow(Box::new(base), Box::new(exp))
    }

    pub fn func(name: &str, arg: Expr) -> Expr {
        Expr::Func(name.to_string(), Box::new(arg))
    }

    pub fn neg(e: Expr) -> Expr {
        Expr::mul(vec![Expr::num(-1.0), e])
    }

    pub fn sub(a: Expr, b: Expr) -> Expr {
        Expr::add(vec![a, Expr::neg(b)])
    }

    pub fn div(a: Expr, b: Expr) -> Expr {
        Expr::mul(vec![a, Expr::pow(b, Expr::num(-1.0))])
    }

    // ---- small helpers ------------------------------------------------------

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Expr::Num(x) => Some(*x),
            _ => None,
        }
    }

    pub fn is_zero(&self) -> bool {
        matches!(self, Expr::Num(x) if *x == 0.0)
    }

    pub fn is_one(&self) -> bool {
        matches!(self, Expr::Num(x) if *x == 1.0)
    }

    /// Does this expression mention the given variable anywhere?
    pub fn contains_var(&self, var: &str) -> bool {
        match self {
            Expr::Num(_) => false,
            Expr::Var(v) => v == var,
            Expr::Add(ts) | Expr::Mul(ts) => ts.iter().any(|t| t.contains_var(var)),
            Expr::Pow(b, e) => b.contains_var(var) || e.contains_var(var),
            Expr::Func(_, a) => a.contains_var(var),
        }
    }

    /// Collect the set of variable names used (sorted, de-duplicated).
    pub fn variables(&self) -> Vec<String> {
        let mut v = Vec::new();
        self.collect_vars(&mut v);
        v.sort();
        v.dedup();
        v
    }

    fn collect_vars(&self, out: &mut Vec<String>) {
        match self {
            Expr::Num(_) => {}
            Expr::Var(name) => out.push(name.clone()),
            Expr::Add(ts) | Expr::Mul(ts) => ts.iter().for_each(|t| t.collect_vars(out)),
            Expr::Pow(b, e) => {
                b.collect_vars(out);
                e.collect_vars(out);
            }
            Expr::Func(_, a) => a.collect_vars(out),
        }
    }

    /// A stable canonical key used to group/sort like terms during simplify.
    pub fn canon_key(&self) -> String {
        match self {
            Expr::Num(x) => format!("0n:{}", x),
            Expr::Var(v) => format!("1v:{}", v),
            Expr::Func(name, a) => format!("2f:{}({})", name, a.canon_key()),
            Expr::Pow(b, e) => format!("3p:({})^({})", b.canon_key(), e.canon_key()),
            Expr::Mul(fs) => {
                let mut keys: Vec<String> = fs.iter().map(|f| f.canon_key()).collect();
                keys.sort();
                format!("4m:[{}]", keys.join(","))
            }
            Expr::Add(ts) => {
                let mut keys: Vec<String> = ts.iter().map(|t| t.canon_key()).collect();
                keys.sort();
                format!("5a:[{}]", keys.join(","))
            }
        }
    }
}

// ---- pretty printing --------------------------------------------------------

/// Format a float, dropping the trailing ".0" on whole numbers.
pub fn fmt_num(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        // Trim to a sensible number of significant digits.
        let s = format!("{:.6}", x);
        let s = s.trim_end_matches('0').trim_end_matches('.');
        // -0.0000001 rounds to "-0.000000": no minus on a zero.
        if s == "-0" { "0".to_string() } else { s.to_string() }
    }
}

// Precedence levels for parenthesization.
const P_ADD: u8 = 1;
const P_MUL: u8 = 2;
const P_POW: u8 = 3;
const P_ATOM: u8 = 4;

impl Expr {
    fn prec(&self) -> u8 {
        match self {
            Expr::Add(_) => P_ADD,
            Expr::Mul(_) => P_MUL,
            Expr::Pow(_, _) => P_POW,
            Expr::Num(x) if *x < 0.0 => P_ADD, // negative literal needs wrapping like a sum
            _ => P_ATOM,
        }
    }

    fn wrap(&self, parent: u8) -> String {
        let s = self.render();
        if self.prec() < parent {
            format!("({})", s)
        } else {
            s
        }
    }

    fn render(&self) -> String {
        match self {
            Expr::Num(x) => fmt_num(*x),
            Expr::Var(v) => v.clone(),
            Expr::Func(name, a) => format!("{}({})", name, a.render()),
            Expr::Pow(b, e) => {
                // A lone negative power reads better as a reciprocal: x^-2 -> 1/x^2.
                if let Expr::Num(n) = **e {
                    if n < 0.0 {
                        let base = b.wrap(P_POW + 1);
                        return if n == -1.0 {
                            format!("1/{}", base)
                        } else {
                            format!("1/{}^{}", base, fmt_num(-n))
                        };
                    }
                }
                format!("{}^{}", b.wrap(P_POW + 1), e.wrap(P_POW))
            }
            Expr::Add(terms) => render_add(terms),
            Expr::Mul(factors) => render_mul(factors),
        }
    }
}

fn render_add(terms: &[Expr]) -> String {
    if terms.is_empty() {
        return "0".to_string();
    }
    let mut out = String::new();
    for (i, t) in terms.iter().enumerate() {
        let s = t.wrap(P_ADD);
        if i == 0 {
            out.push_str(&s);
        } else if let Some(stripped) = s.strip_prefix('-') {
            out.push_str(" - ");
            out.push_str(stripped);
        } else {
            out.push_str(" + ");
            out.push_str(&s);
        }
    }
    out
}

fn render_mul(factors: &[Expr]) -> String {
    // Separate numeric coefficient, numerator factors, and denominator factors
    // (the latter being Pow(base, negative-number)).
    let mut coeff = 1.0_f64;
    let mut numer: Vec<String> = Vec::new();
    let mut denom: Vec<String> = Vec::new();

    for f in factors {
        match f {
            Expr::Num(x) => coeff *= x,
            Expr::Pow(b, e) => {
                if let Expr::Num(n) = **e {
                    if n < 0.0 {
                        let inv = if n == -1.0 {
                            b.wrap(P_POW + 1)
                        } else {
                            format!("{}^{}", b.wrap(P_POW + 1), fmt_num(-n))
                        };
                        denom.push(inv);
                        continue;
                    }
                }
                numer.push(f.wrap(P_MUL));
            }
            _ => numer.push(f.wrap(P_MUL)),
        }
    }

    // Render the numeric coefficient, recognising simple fractions so that
    // 1/3 prints as "/3" rather than "0.333333".
    let (sign, coeff_num, coeff_den) = split_coeff(coeff);
    let mut num_pieces: Vec<String> = Vec::new();
    if let Some(cn) = coeff_num {
        num_pieces.push(cn);
    }
    num_pieces.extend(numer.iter().cloned());
    if num_pieces.is_empty() {
        num_pieces.push("1".to_string());
    }
    let num_str = num_pieces.join("*");

    if let Some(d) = coeff_den {
        denom.push(d);
    }

    let body = if denom.is_empty() {
        num_str
    } else {
        let den_str = if denom.len() == 1 {
            denom[0].clone()
        } else {
            format!("({})", denom.join("*"))
        };
        // Wrap a multi-factor numerator before the slash.
        let num_disp = if num_pieces.len() > 1 {
            format!("({})", num_str)
        } else {
            num_str
        };
        format!("{}/{}", num_disp, den_str)
    };

    format!("{}{}", sign, body)
}

/// Decompose a coefficient into (sign, optional numerator, optional
/// denominator) strings. A coefficient of 1 yields no numerator. Simple
/// fractions (small denominator) are recognised; otherwise a decimal is used.
fn split_coeff(coeff: f64) -> (&'static str, Option<String>, Option<String>) {
    let sign = if coeff < 0.0 { "-" } else { "" };
    let a = coeff.abs();
    if a == 1.0 {
        return (sign, None, None);
    }
    if let Some((p, q)) = rationalize(a) {
        let num = if p == 1 { None } else { Some(p.to_string()) };
        let den = if q == 1 { None } else { Some(q.to_string()) };
        return (sign, num, den);
    }
    (sign, Some(fmt_num(a)), None)
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// Find a simple positive fraction p/q approximating a non-negative `x`,
/// returning None when no small denominator fits (e.g. irrational values).
fn rationalize(x: f64) -> Option<(i64, i64)> {
    if !x.is_finite() || x < 0.0 {
        return None;
    }
    for den in 1..=10000i64 {
        let scaled = x * den as f64;
        if (scaled - scaled.round()).abs() < 1e-9 {
            let n = scaled.round() as i64;
            let g = gcd(n, den).max(1);
            return Some((n / g, den / g));
        }
    }
    None
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.render())
    }
}
