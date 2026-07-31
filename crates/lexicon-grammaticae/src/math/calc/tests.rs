// src/math/calc/tests.rs - Unit tests for the calculator / calculus engine.

use super::evaluate;

fn ev(s: &str) -> String {
    evaluate(s).unwrap_or_else(|e| panic!("evaluate({:?}) failed: {}", s, e))
}

#[test]
fn arithmetic() {
    assert_eq!(ev("2*(3+4)"), "14");
    assert_eq!(ev("2 + 3 * 4"), "14");
    assert_eq!(ev("10 / 4"), "2.5");
    assert_eq!(ev("2^10"), "1024");
    assert_eq!(ev("-3 + 5"), "2");
}

#[test]
fn algebra_simplify() {
    assert_eq!(ev("x + x"), "2*x");
    assert_eq!(ev("x + 2x + 1"), "3*x + 1");
    assert_eq!(ev("x * x"), "x^2");
    assert_eq!(ev("2*x*3"), "6*x");
    // collecting unlike terms keeps them, constant folds
    assert_eq!(ev("x + 1 + x + 1"), "2*x + 2");
}

#[test]
fn expand_products() {
    assert_eq!(ev("expand (x+1)*(x-1)"), "x^2 - 1");
    assert_eq!(ev("expand (x+1)^2"), "x^2 + 2*x + 1");
}

#[test]
fn solve_linear() {
    assert_eq!(ev("solve 2x + 3 = 7"), "x = 2");
    assert_eq!(ev("solve 3x = 9"), "x = 3");
}

#[test]
fn solve_quadratic() {
    // x^2 - 5x + 6 = 0  -> x = 3, 2
    let r = ev("solve x^2 - 5x + 6 = 0");
    assert!(r.contains("x = 3"));
    assert!(r.contains("x = 2"));
}

#[test]
fn differentiation() {
    assert_eq!(ev("d/dx x^2"), "2*x");
    assert_eq!(ev("d/dx x^3"), "3*x^2");
    assert_eq!(ev("diff sin(x)"), "cos(x)");
    // product rule: (x*sin x)' = sin x + x cos x
    let r = ev("diff x*sin(x)");
    assert!(r.contains("sin(x)"));
    assert!(r.contains("cos(x)"));
    // chain rule
    assert_eq!(ev("d/dx exp(x)"), "exp(x)");
}

#[test]
fn integration_indefinite() {
    assert_eq!(ev("integrate x^2"), "x^3/3 + C");
    assert_eq!(ev("integrate x"), "x^2/2 + C");
    assert_eq!(ev("integrate cos(x)"), "sin(x) + C");
}

#[test]
fn integration_definite() {
    // ∫_0^1 x dx = 0.5
    let r = ev("integrate x from 0 to 1");
    assert_eq!(r, "0.5");
    // ∫_0^1 x^2 dx = 1/3
    let r = ev("integrate x^2 from 0 to 1");
    assert!(r.starts_with("0.33"));
}

#[test]
fn integration_by_parts() {
    // ∫ x·sin x dx = sin x − x·cos x
    let r = ev("integrate x*sin(x)");
    assert!(r.contains("sin(x)"), "got {r}");
    assert!(r.contains("x*cos(x)") || r.contains("cos(x)*x"), "got {r}");
    // ∫ x·eˣ dx = x·eˣ − eˣ  (verify numerically at x = 1: 1·e − e + e... = e)
    assert_num("integrate x*exp(x) from 0 to 1", 1.0); // [x·eˣ−eˣ]_0^1 = 0−(−1)=1
    // ∫ ln x dx = x·ln x − x  ->  at [1,e]: (e·1−e) − (1·0−1) = 0+1 = 1
    assert_num("integrate ln(x) from 1 to e", 1.0);
    // ∫ x·ln x dx over [1,e] = e²/4 + 1/4
    assert_num("integrate x*ln(x) from 1 to e", std::f64::consts::E.powi(2) / 4.0 + 0.25);
    // ∫ x²·eˣ dx = eˣ(x²−2x+2); over [0,1]: e·1 − 2 = e − 2
    assert_num("integrate x^2*exp(x) from 0 to 1", std::f64::consts::E - 2.0);
}

/// Evaluate a definite integral and assert it matches `want` within tolerance.
fn assert_num(s: &str, want: f64) {
    let got: f64 = ev(s).parse().unwrap_or_else(|_| panic!("non-numeric result for {s:?}: {}", ev(s)));
    assert!((got - want).abs() < 1e-4, "{s:?} = {got}, wanted {want}");
}

#[test]
fn limits() {
    assert_eq!(ev("lim x->0 sin(x)/x"), "1");
    assert_eq!(ev("lim x->2 x^2"), "4");
}

#[test]
fn taylor_series() {
    // exp(x) ~ 1 + x + x^2/2 + x^3/6 + ...
    let r = ev("taylor exp(x) order 4");
    assert!(r.contains("x^2/2"));
    assert!(r.contains('1'));
}

#[test]
fn errors_are_reported() {
    assert!(evaluate("2 +").is_err());
    assert!(evaluate("solve x + y = 1").is_err()); // ambiguous variable
}
