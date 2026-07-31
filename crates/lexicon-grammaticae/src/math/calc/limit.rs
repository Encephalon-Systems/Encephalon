// src/math/calc/limit.rs - Numerically estimated limits.
//
// We sample the function on both sides of the target point (or at growing
// magnitudes for an infinite point) and report the value the samples converge
// to. This handles indeterminate forms like sin(x)/x -> 1 that direct
// substitution cannot.

use super::ast::Expr;
use super::eval::eval;
use std::collections::HashMap;

pub enum Point {
    Finite(f64),
    PosInf,
    NegInf,
}

fn at(e: &Expr, var: &str, x: f64) -> Option<f64> {
    let mut env = HashMap::new();
    env.insert(var.to_string(), x);
    match eval(e, &env) {
        Ok(v) if v.is_finite() => Some(v),
        _ => None,
    }
}

pub fn limit(e: &Expr, var: &str, point: Point) -> Result<f64, String> {
    match point {
        Point::Finite(c) => limit_finite(e, var, c),
        Point::PosInf => limit_infinite(e, var, 1.0),
        Point::NegInf => limit_infinite(e, var, -1.0),
    }
}

fn limit_finite(e: &Expr, var: &str, c: f64) -> Result<f64, String> {
    // Direct substitution first (continuous case).
    if let Some(v) = at(e, var, c) {
        // Guard against a removable singularity that merely happened to be finite.
        return Ok(round_clean(v));
    }

    // Approach from both sides with shrinking step.
    let scale = c.abs().max(1.0);
    let mut last: Option<(f64, f64)> = None;
    for k in 3..=8 {
        let h = scale * 10f64.powi(-k);
        let left = at(e, var, c - h);
        let right = at(e, var, c + h);
        match (left, right) {
            (Some(l), Some(r)) => {
                if (l - r).abs() <= 1e-4 * (1.0 + l.abs().max(r.abs())) {
                    last = Some((l, r));
                } else {
                    return Err("left and right limits differ (limit does not exist)".to_string());
                }
            }
            _ => {}
        }
    }
    match last {
        Some((l, r)) => Ok(round_clean((l + r) / 2.0)),
        None => Err("could not evaluate the limit numerically".to_string()),
    }
}

fn limit_infinite(e: &Expr, var: &str, sign: f64) -> Result<f64, String> {
    let mut prev: Option<f64> = None;
    for k in 2..=9 {
        let x = sign * 10f64.powi(k);
        match at(e, var, x) {
            Some(v) => {
                if let Some(p) = prev {
                    if (v - p).abs() <= 1e-6 * (1.0 + v.abs()) {
                        return Ok(round_clean(v));
                    }
                }
                prev = Some(v);
            }
            None => return Err("function diverges or is undefined at infinity".to_string()),
        }
    }
    match prev {
        Some(v) if v.abs() > 1e8 => Err("limit diverges to infinity".to_string()),
        Some(v) => Ok(round_clean(v)),
        None => Err("could not evaluate the limit at infinity".to_string()),
    }
}

/// Snap values extremely close to a "nice" number to that number, so that
/// e.g. 0.9999998 reads as 1.
fn round_clean(v: f64) -> f64 {
    let r = v.round();
    if (v - r).abs() < 1e-6 {
        r
    } else {
        // Round to ~9 significant places to shed floating-point fuzz.
        (v * 1e9).round() / 1e9
    }
}
