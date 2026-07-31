// src/math/calc/integrate.rs - Symbolic integration for common elementary
// forms, plus a numerical fallback (Simpson's rule) for definite integrals.

use super::ast::Expr;
use super::diff::differentiate;
use super::eval::eval;
use super::simplify::simplify;
use std::collections::HashMap;

/// How many nested integration-by-parts steps to attempt before giving up.
/// Bounds the recursion for cyclic integrands (e.g. eˣ·sin x) that parts alone
/// never resolves; polynomial × {exp, trig, log} terminates well within this.
const PARTS_DEPTH: usize = 12;

/// Indefinite integral of `e` with respect to `var` (no constant of
/// integration; the caller adds "+ C").
pub fn integrate(e: &Expr, var: &str) -> Result<Expr, String> {
    let e = simplify(e);
    Ok(simplify(&antideriv(&e, var, PARTS_DEPTH)?))
}

fn antideriv(e: &Expr, var: &str, depth: usize) -> Result<Expr, String> {
    // ∫ c dx = c·x  for anything free of `var`.
    if !e.contains_var(var) {
        return Ok(Expr::mul(vec![e.clone(), Expr::var(var)]));
    }

    match e {
        Expr::Add(terms) => {
            let mut parts = Vec::new();
            for t in terms {
                parts.push(antideriv(t, var, depth)?);
            }
            Ok(Expr::add(parts))
        }

        Expr::Var(v) if v == var => {
            // ∫ x dx = x^2 / 2
            Ok(Expr::div(Expr::pow(Expr::var(var), Expr::num(2.0)), Expr::num(2.0)))
        }

        Expr::Mul(factors) => {
            // Pull out factors free of `var`; integrate the dependent part.
            let mut consts = Vec::new();
            let mut dependent = Vec::new();
            for f in factors {
                if f.contains_var(var) {
                    dependent.push(f.clone());
                } else {
                    consts.push(f.clone());
                }
            }
            let inner = if dependent.len() == 1 {
                antideriv(&dependent[0], var, depth)?
            } else {
                // Two or more factors depend on `var`: integrate by parts.
                by_parts(&simplify(&Expr::mul(dependent)), var, depth)?
            };
            consts.push(inner);
            Ok(Expr::mul(consts))
        }

        Expr::Pow(b, ex) => antideriv_pow(b, ex, var),

        Expr::Func(name, arg) => {
            // f(arg) with linear argument a·x + b: ∫f(arg)dx = F(arg)/a.
            let slope = differentiate(arg, var);
            if slope.contains_var(var) {
                return Err(format!("cannot integrate {} (non-linear argument)", e));
            }
            match func_antideriv(name, arg) {
                Ok(f) => Ok(Expr::div(f, slope)),
                // ln, log, inverse-trig have no closed antiderivative table
                // entry; they integrate by parts against dv = dx.
                Err(_) if is_parts_func(name) => by_parts(e, var, depth),
                Err(msg) => Err(msg),
            }
        }

        _ => Err(format!("cannot integrate {} symbolically", e)),
    }
}

/// Integration by parts: ∫ u dv = u·v − ∫ v du.
///
/// `e` is the (constant-free) integrand. Its factors are split into `u` (the
/// one with highest LIATE priority, whose derivative tends to simplify) and
/// `dv` (the rest, which must be integrable). A single non-product integrand
/// such as ln(x) is treated as u with dv = dx.
fn by_parts(e: &Expr, var: &str, depth: usize) -> Result<Expr, String> {
    if depth == 0 {
        return Err(format!("cannot integrate {} (parts recursion limit)", e));
    }

    let factors: Vec<Expr> = match e {
        Expr::Mul(fs) => fs.clone(),
        other => vec![other.clone()],
    };

    // Choose u by the LIATE rule: smaller rank = differentiate this one.
    let u_idx = (0..factors.len())
        .min_by_key(|&i| liate_rank(&factors[i], var))
        .ok_or_else(|| format!("cannot integrate {} by parts", e))?;
    let u = factors[u_idx].clone();
    let dv_factors: Vec<Expr> = factors
        .iter()
        .enumerate()
        .filter_map(|(i, f)| (i != u_idx).then(|| f.clone()))
        .collect();
    let dv = match dv_factors.len() {
        0 => Expr::num(1.0), // bare u (e.g. ln x): integrate against dx
        1 => dv_factors.into_iter().next().unwrap(),
        _ => Expr::mul(dv_factors),
    };

    let v = antideriv(&simplify(&dv), var, depth - 1)?;
    let du = differentiate(&u, var);
    let uv = Expr::mul(vec![u, v.clone()]);
    let v_du = simplify(&Expr::mul(vec![v, du]));
    let rest = antideriv(&v_du, var, depth - 1)?;
    Ok(Expr::sub(uv, rest))
}

/// LIATE priority for picking `u` in integration by parts: Logarithmic (0),
/// Inverse-trig (1), Algebraic (2), Trigonometric (3), Exponential (4). A lower
/// rank is differentiated; the higher-ranked remainder is integrated.
fn liate_rank(e: &Expr, var: &str) -> u8 {
    match e {
        Expr::Func(name, _) => match name.as_str() {
            "ln" | "log" => 0,
            "asin" | "acos" | "atan" | "acot" | "asec" | "acsc" => 1,
            "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "sinh" | "cosh"
            | "tanh" => 3,
            "exp" => 4,
            _ => 3,
        },
        // a^(linear): exponential; x^n: algebraic.
        Expr::Pow(b, ex) if !b.contains_var(var) && ex.contains_var(var) => 4,
        _ => 2, // Var, Num, x^n, and polynomial-shaped sums/products
    }
}

/// Functions that have no entry in `func_antideriv` but become integrable via
/// integration by parts with dv = dx.
fn is_parts_func(name: &str) -> bool {
    matches!(
        name,
        "ln" | "log" | "asin" | "acos" | "atan" | "acot" | "asec" | "acsc"
    )
}

fn antideriv_pow(b: &Expr, ex: &Expr, var: &str) -> Result<Expr, String> {
    let base_has = b.contains_var(var);
    let exp_has = ex.contains_var(var);

    if base_has && !exp_has {
        // (base)^n with constant n. Works when base is linear in var.
        let n = ex
            .as_num()
            .ok_or_else(|| "non-numeric exponent".to_string())?;
        let slope = differentiate(b, var);
        if slope.contains_var(var) {
            return Err("cannot integrate a power of a non-linear base".to_string());
        }
        if n == -1.0 {
            // ∫ (ax+b)^-1 dx = ln(ax+b)/a
            return Ok(Expr::div(Expr::func("ln", (*b).clone()), slope));
        }
        // ∫ (ax+b)^n dx = (ax+b)^(n+1) / (a·(n+1))
        let raised = Expr::pow((*b).clone(), Expr::num(n + 1.0));
        return Ok(Expr::div(raised, Expr::mul(vec![slope, Expr::num(n + 1.0)])));
    }

    if !base_has && exp_has {
        // a^(cx+d): ∫ = a^(cx+d) / (c·ln a)
        let slope = differentiate(ex, var);
        if slope.contains_var(var) {
            return Err("cannot integrate a^(non-linear) symbolically".to_string());
        }
        let denom = Expr::mul(vec![slope, Expr::func("ln", (*b).clone())]);
        return Ok(Expr::div(Expr::pow((*b).clone(), (*ex).clone()), denom));
    }

    Err("cannot integrate this power symbolically".to_string())
}

/// Antiderivative of a named function of its (linear) argument.
fn func_antideriv(name: &str, arg: &Expr) -> Result<Expr, String> {
    let a = arg.clone();
    let f = match name {
        "sin" => Expr::neg(Expr::func("cos", a)),
        "cos" => Expr::func("sin", a),
        "exp" => Expr::func("exp", a),
        "sinh" => Expr::func("cosh", a),
        "cosh" => Expr::func("sinh", a),
        "tan" => Expr::neg(Expr::func("ln", Expr::func("cos", a))),
        "sec" => Expr::func(
            "ln",
            Expr::add(vec![Expr::func("sec", a.clone()), Expr::func("tan", a)]),
        ),
        other => return Err(format!("no elementary antiderivative for {}()", other)),
    };
    Ok(f)
}

/// Definite integral over [lo, hi]. Tries the symbolic antiderivative first,
/// falling back to adaptive Simpson's rule when that is unavailable.
pub fn definite(e: &Expr, var: &str, lo: f64, hi: f64) -> Result<f64, String> {
    if let Ok(f) = integrate(e, var) {
        let mut env = HashMap::new();
        env.insert(var.to_string(), hi);
        let fa = eval(&f, &env);
        env.insert(var.to_string(), lo);
        let fb = eval(&f, &env);
        if let (Ok(top), Ok(bot)) = (fa, fb) {
            if top.is_finite() && bot.is_finite() {
                return Ok(top - bot);
            }
        }
    }
    simpson(e, var, lo, hi)
}

fn simpson(e: &Expr, var: &str, lo: f64, hi: f64) -> Result<f64, String> {
    let n = 1000usize; // even
    let h = (hi - lo) / n as f64;
    let mut env = HashMap::new();
    let f = |x: f64, env: &mut HashMap<String, f64>| -> Result<f64, String> {
        env.insert(var.to_string(), x);
        eval(e, env)
    };
    let mut sum = f(lo, &mut env)? + f(hi, &mut env)?;
    for i in 1..n {
        let x = lo + i as f64 * h;
        let w = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += w * f(x, &mut env)?;
    }
    Ok(sum * h / 3.0)
}
