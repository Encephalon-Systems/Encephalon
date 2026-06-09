// src/math/calc/series.rs - Taylor / Maclaurin series via repeated symbolic
// differentiation evaluated at the expansion point.

use super::ast::Expr;
use super::diff::differentiate;
use super::eval::eval;
use super::simplify::simplify;
use std::collections::HashMap;

/// Taylor expansion of `e` in `var` about `a`, up to and including the
/// `order`-th power. Returns the polynomial Σ f^(k)(a)/k! · (x-a)^k.
pub fn taylor(e: &Expr, var: &str, a: f64, order: usize) -> Result<Expr, String> {
    let mut terms: Vec<Expr> = Vec::new();
    let mut deriv = simplify(e);
    let mut factorial = 1.0_f64;

    // (x - a)
    let shift = if a == 0.0 {
        Expr::var(var)
    } else {
        Expr::sub(Expr::var(var), Expr::num(a))
    };

    for k in 0..=order {
        if k > 0 {
            factorial *= k as f64;
        }
        let mut env = HashMap::new();
        env.insert(var.to_string(), a);
        let value = eval(&deriv, &env)
            .map_err(|_| format!("cannot evaluate derivative {} at {}", k, a))?;

        if value != 0.0 {
            let coeff = value / factorial;
            let power = Expr::pow(shift.clone(), Expr::num(k as f64));
            terms.push(Expr::mul(vec![Expr::num(coeff), power]));
        }

        if k < order {
            deriv = differentiate(&deriv, var);
        }
    }

    if terms.is_empty() {
        return Ok(Expr::num(0.0));
    }
    Ok(simplify(&Expr::add(terms)))
}
