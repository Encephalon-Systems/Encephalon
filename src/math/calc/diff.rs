// src/math/calc/diff.rs - Symbolic differentiation.

use super::ast::Expr;
use super::simplify::simplify;

/// Differentiate `e` with respect to `var` and return the simplified result.
pub fn differentiate(e: &Expr, var: &str) -> Expr {
    simplify(&d(e, var))
}

fn d(e: &Expr, var: &str) -> Expr {
    match e {
        Expr::Num(_) => Expr::num(0.0),
        Expr::Var(v) => {
            if v == var {
                Expr::num(1.0)
            } else {
                Expr::num(0.0)
            }
        }
        Expr::Add(terms) => Expr::add(terms.iter().map(|t| d(t, var)).collect()),
        Expr::Mul(factors) => {
            // Generalised product rule: d(∏ f_i) = Σ_i f_i' · ∏_{j≠i} f_j
            let mut sum_terms = Vec::new();
            for i in 0..factors.len() {
                let mut prod = vec![d(&factors[i], var)];
                for (j, f) in factors.iter().enumerate() {
                    if j != i {
                        prod.push(f.clone());
                    }
                }
                sum_terms.push(Expr::mul(prod));
            }
            Expr::add(sum_terms)
        }
        Expr::Pow(b, ex) => {
            if !e.contains_var(var) {
                return Expr::num(0.0);
            }
            let base_has = b.contains_var(var);
            let exp_has = ex.contains_var(var);
            if !exp_has {
                // Power rule + chain: n·b^(n-1)·b'
                Expr::mul(vec![
                    (**ex).clone(),
                    Expr::pow((**b).clone(), Expr::sub((**ex).clone(), Expr::num(1.0))),
                    d(b, var),
                ])
            } else if !base_has {
                // a^u  ->  a^u · ln(a) · u'
                Expr::mul(vec![
                    Expr::pow((**b).clone(), (**ex).clone()),
                    Expr::func("ln", (**b).clone()),
                    d(ex, var),
                ])
            } else {
                // General f^g -> f^g · (g'·ln f + g·f'/f)
                Expr::mul(vec![
                    Expr::pow((**b).clone(), (**ex).clone()),
                    Expr::add(vec![
                        Expr::mul(vec![d(ex, var), Expr::func("ln", (**b).clone())]),
                        Expr::mul(vec![
                            (**ex).clone(),
                            Expr::div(d(b, var), (**b).clone()),
                        ]),
                    ]),
                ])
            }
        }
        Expr::Func(name, arg) => {
            // Chain rule: f'(arg) · arg'
            Expr::mul(vec![outer_derivative(name, arg), d(arg, var)])
        }
    }
}

/// Derivative of a named function with respect to its argument.
fn outer_derivative(name: &str, arg: &Expr) -> Expr {
    let a = arg.clone();
    match name {
        "sin" => Expr::func("cos", a),
        "cos" => Expr::neg(Expr::func("sin", a)),
        "tan" => Expr::pow(Expr::func("sec", a), Expr::num(2.0)),
        "cot" => Expr::neg(Expr::pow(Expr::func("csc", a), Expr::num(2.0))),
        "sec" => Expr::mul(vec![Expr::func("sec", a.clone()), Expr::func("tan", a)]),
        "csc" => Expr::neg(Expr::mul(vec![
            Expr::func("csc", a.clone()),
            Expr::func("cot", a),
        ])),
        "exp" => Expr::func("exp", a),
        "ln" => Expr::div(Expr::num(1.0), a),
        "log" => Expr::div(
            Expr::num(1.0),
            Expr::mul(vec![a, Expr::func("ln", Expr::num(10.0))]),
        ),
        "sqrt" => Expr::div(
            Expr::num(1.0),
            Expr::mul(vec![Expr::num(2.0), Expr::func("sqrt", a)]),
        ),
        "asin" => Expr::div(
            Expr::num(1.0),
            Expr::func(
                "sqrt",
                Expr::sub(Expr::num(1.0), Expr::pow(a, Expr::num(2.0))),
            ),
        ),
        "acos" => Expr::neg(Expr::div(
            Expr::num(1.0),
            Expr::func(
                "sqrt",
                Expr::sub(Expr::num(1.0), Expr::pow(a, Expr::num(2.0))),
            ),
        )),
        "atan" => Expr::div(
            Expr::num(1.0),
            Expr::add(vec![Expr::num(1.0), Expr::pow(a, Expr::num(2.0))]),
        ),
        "sinh" => Expr::func("cosh", a),
        "cosh" => Expr::func("sinh", a),
        "tanh" => Expr::sub(
            Expr::num(1.0),
            Expr::pow(Expr::func("tanh", a), Expr::num(2.0)),
        ),
        "abs" => Expr::div(arg.clone(), Expr::func("abs", a)),
        // Unknown function: leave a formal derivative marker.
        other => Expr::func(&format!("{}'", other), a),
    }
}
