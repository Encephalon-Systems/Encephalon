// src/math/calc/parser.rs - Tokenizer and recursive-descent parser.
//
// Grammar (lowest to highest precedence):
//   add    := mul ( ('+' | '-') mul )*
//   mul    := unary ( ('*' | '/') unary | <implicit> unary )*
//   unary  := ('-' | '+') unary | power
//   power  := atom ('^' unary)?           (right associative via unary)
//   atom   := NUMBER | NAME '(' add ')' | NAME | '(' add ')'
//
// Implicit multiplication lets "2x", "2(x+1)", "(x+1)(x-1)" and "x y" work.

use super::ast::Expr;

const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "asin", "acos", "atan", "arcsin", "arccos", "arctan",
    "sinh", "cosh", "tanh", "ln", "log", "exp", "sqrt", "abs",
];

fn is_func(name: &str) -> bool {
    FUNCS.contains(&name)
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Eq,
    Comma,
    Arrow,
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '+' => {
                toks.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    toks.push(Tok::Arrow);
                    i += 2;
                } else {
                    toks.push(Tok::Minus);
                    i += 1;
                }
            }
            '*' => {
                toks.push(Tok::Star);
                i += 1;
            }
            '/' => {
                toks.push(Tok::Slash);
                i += 1;
            }
            '^' => {
                toks.push(Tok::Caret);
                i += 1;
            }
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            '=' => {
                toks.push(Tok::Eq);
                i += 1;
            }
            ',' => {
                toks.push(Tok::Comma);
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                let n: f64 = s
                    .parse()
                    .map_err(|_| format!("invalid number '{}'", s))?;
                toks.push(Tok::Num(n));
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                toks.push(Tok::Name(s));
            }
            other => return Err(format!("unexpected character '{}'", other)),
        }
    }
    Ok(toks)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>) -> Self {
        Parser { toks, pos: 0 }
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn expect(&mut self, t: Tok) -> Result<(), String> {
        if self.peek() == Some(&t) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected {:?}, found {:?}", t, self.peek()))
        }
    }

    fn parse_add(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_mul()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.pos += 1;
                    let right = self.parse_mul()?;
                    left = Expr::add(vec![left, right]);
                }
                Some(Tok::Minus) => {
                    self.pos += 1;
                    let right = self.parse_mul()?;
                    left = Expr::sub(left, right);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    left = Expr::mul(vec![left, right]);
                }
                Some(Tok::Slash) => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    left = Expr::div(left, right);
                }
                // Implicit multiplication: a factor directly followed by something
                // that can start an atom.
                Some(Tok::Num(_)) | Some(Tok::Name(_)) | Some(Tok::LParen) => {
                    let right = self.parse_unary()?;
                    left = Expr::mul(vec![left, right]);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.pos += 1;
                Ok(Expr::neg(self.parse_unary()?))
            }
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_atom()?;
        if self.peek() == Some(&Tok::Caret) {
            self.pos += 1;
            let exp = self.parse_unary()?; // right associative, allows -ve exponents
            Ok(Expr::pow(base, exp))
        } else {
            Ok(base)
        }
    }

    fn parse_atom(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(Expr::num(n)),
            Some(Tok::LParen) => {
                let e = self.parse_add()?;
                self.expect(Tok::RParen)?;
                Ok(e)
            }
            Some(Tok::Name(name)) => {
                if is_func(&name) && self.peek() == Some(&Tok::LParen) {
                    self.pos += 1;
                    let arg = self.parse_add()?;
                    self.expect(Tok::RParen)?;
                    Ok(Expr::func(&normalize_func(&name), arg))
                } else {
                    Ok(Expr::var(&name))
                }
            }
            other => Err(format!("unexpected token {:?}", other)),
        }
    }
}

fn normalize_func(name: &str) -> String {
    match name {
        "arcsin" => "asin",
        "arccos" => "acos",
        "arctan" => "atan",
        other => other,
    }
    .to_string()
}

/// Parse a plain expression. An error is returned if input remains unconsumed.
pub fn parse(src: &str) -> Result<Expr, String> {
    let toks = tokenize(src)?;
    if toks.is_empty() {
        return Err("empty expression".to_string());
    }
    let mut p = Parser::new(toks);
    let e = p.parse_add()?;
    if p.pos != p.toks.len() {
        return Err(format!("unexpected trailing input near {:?}", p.peek()));
    }
    Ok(e)
}

/// Parse `lhs = rhs` into a pair of expressions.
pub fn parse_equation(src: &str) -> Result<(Expr, Expr), String> {
    let toks = tokenize(src)?;
    let eq_pos = toks.iter().position(|t| *t == Tok::Eq);
    match eq_pos {
        Some(idx) => {
            let left_src: Vec<Tok> = toks[..idx].to_vec();
            let right_src: Vec<Tok> = toks[idx + 1..].to_vec();
            let mut lp = Parser::new(left_src);
            let lhs = lp.parse_add()?;
            if lp.pos != lp.toks.len() {
                return Err("trailing input on left of '='".to_string());
            }
            let mut rp = Parser::new(right_src);
            let rhs = rp.parse_add()?;
            if rp.pos != rp.toks.len() {
                return Err("trailing input on right of '='".to_string());
            }
            Ok((lhs, rhs))
        }
        // No '=' given: treat the expression as "expr = 0".
        None => Ok((parse(src)?, Expr::num(0.0))),
    }
}
