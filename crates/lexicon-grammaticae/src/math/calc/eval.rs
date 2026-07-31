// src/math/calc/eval.rs - Numeric evaluation of an expression tree.

use super::ast::Expr;
use std::collections::HashMap;

/// The recognised mathematical constants.
pub fn constants() -> HashMap<String, f64> {
    let mut m = HashMap::new();
    m.insert("pi".to_string(), std::f64::consts::PI);
    m.insert("e".to_string(), std::f64::consts::E);
    m.insert("tau".to_string(), std::f64::consts::TAU);
    m
}

/// Evaluate `e` to a number. `env` supplies variable values; built-in constants
/// (pi, e, tau) are always available but can be overridden by `env`.
pub fn eval(e: &Expr, env: &HashMap<String, f64>) -> Result<f64, String> {
    match e {
        Expr::Num(x) => Ok(*x),
        Expr::Var(name) => env
            .get(name)
            .copied()
            .or_else(|| constants().get(name).copied())
            .ok_or_else(|| format!("unknown variable '{}'", name)),
        Expr::Add(terms) => {
            let mut sum = 0.0;
            for t in terms {
                sum += eval(t, env)?;
            }
            Ok(sum)
        }
        Expr::Mul(factors) => {
            let mut prod = 1.0;
            for f in factors {
                prod *= eval(f, env)?;
            }
            Ok(prod)
        }
        Expr::Pow(b, ex) => {
            let base = eval(b, env)?;
            let exp = eval(ex, env)?;
            Ok(base.powf(exp))
        }
        Expr::Func(name, arg) => {
            let x = eval(arg, env)?;
            apply_func(name, x)
        }
    }
}

pub fn apply_func(name: &str, x: f64) -> Result<f64, String> {
    let v = match name {
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "cot" => 1.0 / x.tan(),
        "sec" => 1.0 / x.cos(),
        "csc" => 1.0 / x.sin(),
        "asin" => x.asin(),
        "acos" => x.acos(),
        "atan" => x.atan(),
        "sinh" => x.sinh(),
        "cosh" => x.cosh(),
        "tanh" => x.tanh(),
        "ln" => x.ln(),
        "log" => x.log10(),
        "exp" => x.exp(),
        "sqrt" => x.sqrt(),
        "abs" => x.abs(),
        other => return Err(format!("unknown function '{}'", other)),
    };
    Ok(v)
}

/// Evaluate using only the built-in constants (no free variables allowed).
pub fn eval_const(e: &Expr) -> Result<f64, String> {
    eval(e, &HashMap::new())
}
