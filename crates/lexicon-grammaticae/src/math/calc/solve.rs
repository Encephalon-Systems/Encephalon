// src/math/calc/solve.rs - Solve polynomial equations (linear & quadratic) for
// a single variable. Higher-degree equations are reported as unsupported.

use super::ast::{fmt_num, Expr};
use super::eval::eval_const;
use super::simplify::expand;

pub struct Solution {
    pub var: String,
    pub roots: Vec<String>,
    pub note: Option<String>,
}

/// Solve `lhs = rhs` for `var` (or the lone variable, if `var` is None).
pub fn solve(lhs: &Expr, rhs: &Expr, var: Option<&str>) -> Result<Solution, String> {
    // Move everything to one side: lhs - rhs = 0.
    let poly = expand(&Expr::sub(lhs.clone(), rhs.clone()));

    let var = match var {
        Some(v) => v.to_string(),
        None => {
            let vars: Vec<String> = poly
                .variables()
                .into_iter()
                .filter(|v| v != "pi" && v != "e" && v != "tau")
                .collect();
            match vars.len() {
                0 => return Err("no variable to solve for".to_string()),
                1 => vars[0].clone(),
                _ => {
                    return Err(format!(
                        "multiple variables {:?}; specify which to solve for",
                        vars
                    ))
                }
            }
        }
    };

    let coeffs = poly_coeffs(&poly, &var)
        .ok_or_else(|| format!("equation is not a polynomial in '{}'", var))?;

    // Trim trailing (high-degree) zero coefficients.
    let mut coeffs = coeffs;
    while coeffs.len() > 1 && *coeffs.last().unwrap() == 0.0 {
        coeffs.pop();
    }

    match coeffs.len() {
        0 | 1 => {
            // Constant equation.
            let c = coeffs.first().copied().unwrap_or(0.0);
            if c == 0.0 {
                Ok(Solution {
                    var,
                    roots: vec![],
                    note: Some("identity: true for all values".to_string()),
                })
            } else {
                Ok(Solution {
                    var,
                    roots: vec![],
                    note: Some("no solution (contradiction)".to_string()),
                })
            }
        }
        2 => {
            // c1*x + c0 = 0
            let (c0, c1) = (coeffs[0], coeffs[1]);
            let root = -c0 / c1;
            Ok(Solution {
                var,
                roots: vec![fmt_num(root)],
                note: None,
            })
        }
        3 => {
            // c2*x^2 + c1*x + c0 = 0
            let (c0, c1, c2) = (coeffs[0], coeffs[1], coeffs[2]);
            let disc = c1 * c1 - 4.0 * c2 * c0;
            if disc >= 0.0 {
                let sq = disc.sqrt();
                let r1 = (-c1 + sq) / (2.0 * c2);
                let r2 = (-c1 - sq) / (2.0 * c2);
                let roots = if r1 == r2 {
                    vec![fmt_num(r1)]
                } else {
                    vec![fmt_num(r1), fmt_num(r2)]
                };
                Ok(Solution {
                    var,
                    roots,
                    note: None,
                })
            } else {
                let re = -c1 / (2.0 * c2);
                let im = (-disc).sqrt() / (2.0 * c2).abs();
                Ok(Solution {
                    var,
                    roots: vec![
                        format!("{} + {}i", fmt_num(re), fmt_num(im)),
                        format!("{} - {}i", fmt_num(re), fmt_num(im)),
                    ],
                    note: Some("complex roots".to_string()),
                })
            }
        }
        n => Err(format!(
            "degree-{} equations are not supported (only linear and quadratic)",
            n - 1
        )),
    }
}

/// Extract polynomial coefficients [c0, c1, c2, ...] of `expr` in `var`,
/// requiring every coefficient to reduce to a number. Returns None if `expr`
/// is not such a polynomial.
fn poly_coeffs(expr: &Expr, var: &str) -> Option<Vec<f64>> {
    let terms: Vec<Expr> = match expr {
        Expr::Add(ts) => ts.clone(),
        other => vec![other.clone()],
    };

    let mut coeffs: Vec<f64> = Vec::new();
    for t in &terms {
        let (power, coeff) = term_power_coeff(t, var)?;
        if power >= coeffs.len() {
            coeffs.resize(power + 1, 0.0);
        }
        coeffs[power] += coeff;
    }
    if coeffs.is_empty() {
        coeffs.push(0.0);
    }
    Some(coeffs)
}

fn term_power_coeff(term: &Expr, var: &str) -> Option<(usize, f64)> {
    let factors: Vec<Expr> = match term {
        Expr::Mul(fs) => fs.clone(),
        other => vec![other.clone()],
    };

    let mut power: usize = 0;
    let mut coeff: f64 = 1.0;
    for f in &factors {
        match f {
            Expr::Var(v) if v == var => power += 1,
            Expr::Pow(b, e) if matches!(&**b, Expr::Var(v) if v == var) => {
                let n = e.as_num()?;
                if n < 0.0 || n != n.trunc() {
                    return None; // not a polynomial term
                }
                power += n as usize;
            }
            other => {
                if other.contains_var(var) {
                    return None;
                }
                // Coefficient piece: must reduce to a number.
                coeff *= eval_const(other).ok()?;
            }
        }
    }
    Some((power, coeff))
}
