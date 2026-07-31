// src/math/calc/simplify.rs - Canonical simplification of expression trees.
//
// The strategy is bottom-up: simplify children, flatten n-ary Add/Mul, fold
// numeric constants, collect like terms (sums) and combine powers of a common
// base (products), then apply the usual identity rules.

use super::ast::Expr;

pub fn simplify(e: &Expr) -> Expr {
    match e {
        Expr::Num(_) | Expr::Var(_) => e.clone(),

        Expr::Func(name, arg) => simplify_func(name, &simplify(arg)),

        Expr::Pow(b, ex) => simplify_pow(simplify(b), simplify(ex)),

        Expr::Add(terms) => {
            let simplified: Vec<Expr> = terms.iter().map(simplify).collect();
            simplify_add(simplified)
        }

        Expr::Mul(factors) => {
            let simplified: Vec<Expr> = factors.iter().map(simplify).collect();
            simplify_mul(simplified)
        }
    }
}

/// Split a term into (numeric coefficient, remaining product).
fn coeff_and_rest(e: &Expr) -> (f64, Expr) {
    match e {
        Expr::Num(x) => (*x, Expr::num(1.0)),
        Expr::Mul(fs) => {
            let mut coeff = 1.0;
            let mut rest: Vec<Expr> = Vec::new();
            for f in fs {
                if let Expr::Num(x) = f {
                    coeff *= x;
                } else {
                    rest.push(f.clone());
                }
            }
            let rest = match rest.len() {
                0 => Expr::num(1.0),
                1 => rest.pop().unwrap(),
                _ => Expr::Mul(rest),
            };
            (coeff, rest)
        }
        _ => (1.0, e.clone()),
    }
}

/// Split a factor into (base, exponent).
fn base_and_exp(e: &Expr) -> (Expr, Expr) {
    match e {
        Expr::Pow(b, ex) => ((**b).clone(), (**ex).clone()),
        _ => (e.clone(), Expr::num(1.0)),
    }
}

fn flatten(kind_add: bool, items: Vec<Expr>) -> Vec<Expr> {
    let mut out = Vec::new();
    for it in items {
        match (&it, kind_add) {
            (Expr::Add(inner), true) => out.extend(inner.clone()),
            (Expr::Mul(inner), false) => out.extend(inner.clone()),
            _ => out.push(it),
        }
    }
    out
}

fn simplify_add(terms: Vec<Expr>) -> Expr {
    let terms = flatten(true, terms);

    let mut constant = 0.0_f64;
    // (canonical key of rest, accumulated coefficient, rest expr)
    let mut groups: Vec<(String, f64, Expr)> = Vec::new();

    for t in terms {
        let (coeff, rest) = coeff_and_rest(&t);
        if rest.is_one() {
            constant += coeff;
            continue;
        }
        let key = rest.canon_key();
        if let Some(g) = groups.iter_mut().find(|g| g.0 == key) {
            g.1 += coeff;
        } else {
            groups.push((key, coeff, rest));
        }
    }

    let mut result: Vec<Expr> = Vec::new();
    for (_, coeff, rest) in groups {
        if coeff == 0.0 {
            continue;
        } else if coeff == 1.0 {
            result.push(rest);
        } else {
            result.push(simplify_mul(vec![Expr::num(coeff), rest]));
        }
    }
    if constant != 0.0 {
        result.push(Expr::num(constant));
    }

    sort_terms(&mut result);
    match result.len() {
        0 => Expr::num(0.0),
        1 => result.pop().unwrap(),
        _ => Expr::Add(result),
    }
}

fn simplify_mul(factors: Vec<Expr>) -> Expr {
    let factors = flatten(false, factors);

    let mut coeff = 1.0_f64;
    // (canonical key of base, base expr, accumulated exponents)
    let mut groups: Vec<(String, Expr, Vec<Expr>)> = Vec::new();

    for f in factors {
        if let Expr::Num(x) = f {
            coeff *= x;
            continue;
        }
        let (base, exp) = base_and_exp(&f);
        let key = base.canon_key();
        if let Some(g) = groups.iter_mut().find(|g| g.0 == key) {
            g.2.push(exp);
        } else {
            groups.push((key, base, vec![exp]));
        }
    }

    if coeff == 0.0 {
        return Expr::num(0.0);
    }

    let mut result: Vec<Expr> = Vec::new();
    for (_, base, exps) in groups {
        let exp = if exps.len() == 1 {
            exps.into_iter().next().unwrap()
        } else {
            simplify_add(exps)
        };
        let factor = simplify_pow(base, exp);
        if factor.is_one() {
            continue;
        }
        // A power may have collapsed to a number (e.g. 2^3 -> 8).
        if let Expr::Num(x) = factor {
            coeff *= x;
        } else {
            result.push(factor);
        }
    }

    if coeff == 0.0 {
        return Expr::num(0.0);
    }
    if coeff != 1.0 {
        result.insert(0, Expr::num(coeff));
    }

    sort_factors(&mut result);
    match result.len() {
        0 => Expr::num(1.0),
        1 => result.pop().unwrap(),
        _ => Expr::Mul(result),
    }
}

fn simplify_pow(base: Expr, exp: Expr) -> Expr {
    // Numeric folding.
    if let (Some(b), Some(e)) = (base.as_num(), exp.as_num()) {
        if b == 0.0 && e == 0.0 {
            return Expr::num(1.0); // conventional
        }
        let v = b.powf(e);
        if v.is_finite() {
            return Expr::num(v);
        }
    }
    if exp.is_zero() {
        return Expr::num(1.0);
    }
    if exp.is_one() {
        return base;
    }
    if base.is_one() {
        return Expr::num(1.0);
    }
    if base.is_zero() {
        return Expr::num(0.0);
    }
    // (a^b)^c -> a^(b*c)
    if let Expr::Pow(inner_b, inner_e) = base {
        let new_exp = simplify_mul(vec![(*inner_e).clone(), exp]);
        return simplify_pow((*inner_b).clone(), new_exp);
    }
    Expr::pow(base, exp)
}

fn simplify_func(name: &str, arg: &Expr) -> Expr {
    // Fold a handful of exact values; otherwise evaluate numerically when the
    // argument is a pure number.
    if let Some(x) = arg.as_num() {
        let v = match name {
            "sin" => Some(x.sin()),
            "cos" => Some(x.cos()),
            "tan" => Some(x.tan()),
            "exp" => Some(x.exp()),
            "ln" => {
                if x > 0.0 {
                    Some(x.ln())
                } else {
                    None
                }
            }
            "log" => {
                if x > 0.0 {
                    Some(x.log10())
                } else {
                    None
                }
            }
            "sqrt" => {
                if x >= 0.0 {
                    Some(x.sqrt())
                } else {
                    None
                }
            }
            "abs" => Some(x.abs()),
            _ => None,
        };
        if let Some(v) = v {
            if v.is_finite() {
                return Expr::num(v);
            }
        }
    }
    // Identities.
    match (name, arg) {
        ("ln", Expr::Var(v)) if v == "e" => return Expr::num(1.0),
        ("exp", e) if e.is_zero() => return Expr::num(1.0),
        ("sqrt", e) => {
            // sqrt(x) -> x^(1/2)
            return simplify_pow(e.clone(), Expr::num(0.5));
        }
        _ => {}
    }
    Expr::func(name, arg.clone())
}

fn sort_terms(v: &mut [Expr]) {
    use std::cmp::Ordering;
    // Highest-degree terms first (so "x^2 + 2*x + 1"); pure numbers sort last
    // within a degree; ties broken canonically for stability.
    v.sort_by(|a, b| {
        let (da, db) = (degree(a), degree(b));
        db.partial_cmp(&da).unwrap_or(Ordering::Equal).then_with(|| {
            let an = matches!(a, Expr::Num(_));
            let bn = matches!(b, Expr::Num(_));
            match (an, bn) {
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                _ => a.canon_key().cmp(&b.canon_key()),
            }
        })
    });
}

/// Total polynomial degree of a term, used only for display ordering.
fn degree(e: &Expr) -> f64 {
    match e {
        Expr::Num(_) => 0.0,
        Expr::Var(_) => 1.0,
        Expr::Func(_, _) => 0.0,
        Expr::Pow(b, ex) => degree(b) * ex.as_num().unwrap_or(1.0),
        Expr::Mul(fs) => fs.iter().map(degree).sum(),
        Expr::Add(ts) => ts.iter().map(degree).fold(0.0, f64::max),
    }
}

fn sort_factors(v: &mut [Expr]) {
    // Keep a leading numeric coefficient first, then sort the rest.
    v.sort_by(|a, b| {
        let an = matches!(a, Expr::Num(_));
        let bn = matches!(b, Expr::Num(_));
        match (an, bn) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.canon_key().cmp(&b.canon_key()),
        }
    });
}

/// Distribute products over sums and expand integer powers of sums, then
/// simplify. Used before equation solving so like terms line up.
pub fn expand(e: &Expr) -> Expr {
    let expanded = expand_inner(e);
    simplify(&expanded)
}

fn expand_inner(e: &Expr) -> Expr {
    match e {
        Expr::Num(_) | Expr::Var(_) => e.clone(),
        Expr::Func(name, a) => Expr::func(name, expand_inner(a)),
        Expr::Add(terms) => Expr::Add(terms.iter().map(expand_inner).collect()),
        Expr::Mul(factors) => {
            let parts: Vec<Expr> = factors.iter().map(expand_inner).collect();
            // Fold a running product, distributing over any Add encountered.
            let mut acc = vec![Expr::num(1.0)];
            for p in parts {
                let p_terms: Vec<Expr> = match &p {
                    Expr::Add(ts) => ts.clone(),
                    other => vec![other.clone()],
                };
                let mut next = Vec::new();
                for a in &acc {
                    for t in &p_terms {
                        next.push(Expr::mul(vec![a.clone(), t.clone()]));
                    }
                }
                acc = next;
            }
            Expr::Add(acc)
        }
        Expr::Pow(b, ex) => {
            let base = expand_inner(b);
            // Expand (sum)^n for small non-negative integer n.
            if let (Expr::Add(_), Some(n)) = (&base, ex.as_num()) {
                if n >= 0.0 && n == n.trunc() && n <= 8.0 {
                    let n = n as u32;
                    let mut acc = Expr::num(1.0);
                    for _ in 0..n {
                        acc = expand_inner(&Expr::mul(vec![acc, base.clone()]));
                    }
                    return acc;
                }
            }
            Expr::pow(base, expand_inner(ex))
        }
    }
}
