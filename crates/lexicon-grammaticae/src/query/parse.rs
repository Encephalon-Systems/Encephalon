//! Tokenizer and recursive-descent parser for the query language.
//!
//! Grammar:
//!
//! ```text
//! query      := DOMAIN [ "where" conjunction ] [ "limit" INT ]
//! conjunction:= term { "and" term }
//! term       := [ "not" ] predicate
//! predicate  := WORD [ ARG ] [ CMP NUMBER ]
//! ```
//!
//! Errors name the offending token and say what was expected. A query language
//! whose failure mode is an empty result set is worse than useless — the caller
//! cannot tell "nothing matched" from "you typed it wrong" — so every rejection
//! here is explicit.

use super::{Cmp, Domain, Predicate, Query};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ParseError {}

fn err<T>(msg: impl Into<String>) -> Result<T, ParseError> {
    Err(ParseError { message: msg.into() })
}

/// Split into tokens. Comparison operators are split off adjacent words so
/// `len<5` and `len < 5` parse the same.
fn tokenize(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            '>' | '<' | '=' => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                let mut op = c.to_string();
                if chars.peek() == Some(&'=') {
                    op.push('=');
                    chars.next();
                }
                out.push(op);
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn as_cmp(tok: &str) -> Option<Cmp> {
    match tok {
        ">" => Some(Cmp::Gt),
        ">=" => Some(Cmp::Ge),
        "<" => Some(Cmp::Lt),
        "<=" => Some(Cmp::Le),
        "=" | "==" => Some(Cmp::Eq),
        _ => None,
    }
}

/// Predicates each domain admits, used both to validate and to produce a
/// helpful error. Keeping this next to the parser means a new predicate cannot
/// be added without deciding which domain it belongs to.
fn allowed(domain: Domain) -> &'static [&'static str] {
    match domain {
        Domain::Words => &["tag", "kind_of", "property", "field", "similar_to"],
        Domain::Patterns => &["purpose", "slot", "len", "named"],
        Domain::Sentences => &["valid", "contains"],
    }
}

pub fn parse(input: &str) -> Result<Query, ParseError> {
    let toks = tokenize(input);
    if toks.is_empty() {
        return err("empty query — start with a domain: words, patterns or sentences");
    }

    let domain = match Domain::parse(&toks[0].to_lowercase()) {
        Some(d) => d,
        None => {
            return err(format!(
                "unknown domain {:?} — expected words, patterns or sentences",
                toks[0]
            ))
        }
    };

    let mut i = 1;
    let mut predicates = Vec::new();
    let mut limit = None;

    if i < toks.len() && toks[i].eq_ignore_ascii_case("where") {
        i += 1;
        loop {
            let (pred, next) = parse_term(&toks, i, domain)?;
            predicates.push(pred);
            i = next;
            if i < toks.len() && toks[i].eq_ignore_ascii_case("and") {
                i += 1;
                continue;
            }
            break;
        }
    }

    if i < toks.len() && toks[i].eq_ignore_ascii_case("limit") {
        i += 1;
        let Some(n) = toks.get(i) else {
            return err("`limit` needs a number");
        };
        match n.parse::<usize>() {
            Ok(n) => limit = Some(n),
            Err(_) => return err(format!("`limit` needs a number, got {n:?}")),
        }
        i += 1;
    }

    if i < toks.len() {
        return err(format!(
            "unexpected {:?} after the query — did you mean `and {}`?",
            toks[i], toks[i]
        ));
    }

    Ok(Query { domain, predicates, limit })
}

fn parse_term(
    toks: &[String],
    mut i: usize,
    domain: Domain,
) -> Result<(Predicate, usize), ParseError> {
    let mut negated = false;
    if i < toks.len() && toks[i].eq_ignore_ascii_case("not") {
        negated = true;
        i += 1;
    }
    let (pred, next) = parse_predicate(toks, i, domain)?;
    Ok((
        if negated { Predicate::Not(Box::new(pred)) } else { pred },
        next,
    ))
}

fn parse_predicate(
    toks: &[String],
    i: usize,
    domain: Domain,
) -> Result<(Predicate, usize), ParseError> {
    let Some(name) = toks.get(i) else {
        return err("expected a condition after `where`");
    };
    let key = name.to_lowercase();
    let ok = allowed(domain);
    if !ok.contains(&key.as_str()) {
        return err(format!(
            "{:?} is not a condition on {} — try: {}",
            name,
            domain.name(),
            ok.join(", ")
        ));
    }

    // Argument-free predicates.
    if key == "valid" {
        return Ok((Predicate::Valid, i + 1));
    }

    // `len` takes only a comparison.
    if key == "len" {
        let (cmp, n, next) = parse_cmp(toks, i + 1, "len")?;
        return Ok((Predicate::Len(cmp, n), next));
    }

    let Some(arg) = toks.get(i + 1) else {
        return err(format!("`{key}` needs an argument"));
    };
    let arg = arg.clone();
    let mut next = i + 2;

    let pred = match key.as_str() {
        "tag" => Predicate::Tag(arg),
        "kind_of" => Predicate::KindOf(arg.to_lowercase()),
        "property" => Predicate::Property(arg.to_lowercase()),
        "field" => Predicate::Field(arg),
        "purpose" => Predicate::Purpose(arg),
        "slot" => Predicate::Slot(arg),
        "named" => Predicate::Named(arg.to_lowercase()),
        "contains" => Predicate::Contains(arg.to_lowercase()),
        "similar_to" => {
            // The comparison is optional; bare `similar_to dog` means "> 0",
            // i.e. shares any ancestor at all.
            if toks.get(next).and_then(|t| as_cmp(t)).is_some() {
                let (cmp, n, after) = parse_cmp(toks, next, "similar_to")?;
                next = after;
                return Ok((Predicate::SimilarTo(arg.to_lowercase(), cmp, n), next));
            }
            Predicate::SimilarTo(arg.to_lowercase(), Cmp::Gt, 0.0)
        }
        _ => unreachable!("allowed() and this match must agree"),
    };
    Ok((pred, next))
}

fn parse_cmp(toks: &[String], i: usize, what: &str) -> Result<(Cmp, f64, usize), ParseError> {
    let Some(op) = toks.get(i) else {
        return err(format!("`{what}` needs a comparison, e.g. `{what} > 0.7`"));
    };
    let Some(cmp) = as_cmp(op) else {
        return err(format!("expected a comparison after `{what}`, got {op:?}"));
    };
    let Some(num) = toks.get(i + 1) else {
        return err(format!("`{what} {op}` needs a number"));
    };
    match num.parse::<f64>() {
        Ok(n) => Ok((cmp, n, i + 2)),
        Err(_) => err(format!("expected a number after `{what} {op}`, got {num:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_conjunction_with_a_comparison() {
        let q = parse("words where tag NounSg and similar_to dog > 0.7 limit 5").unwrap();
        assert_eq!(q.domain, Domain::Words);
        assert_eq!(q.limit, Some(5));
        assert_eq!(
            q.predicates,
            vec![
                Predicate::Tag("NounSg".into()),
                Predicate::SimilarTo("dog".into(), Cmp::Gt, 0.7),
            ]
        );
    }

    #[test]
    fn operators_need_no_surrounding_space() {
        assert_eq!(
            parse("patterns where len<5").unwrap().predicates,
            parse("patterns where len < 5").unwrap().predicates
        );
    }

    #[test]
    fn not_wraps_the_following_predicate() {
        let q = parse("words where not tag VerbBase").unwrap();
        assert_eq!(
            q.predicates,
            vec![Predicate::Not(Box::new(Predicate::Tag("VerbBase".into())))]
        );
    }

    /// A predicate belonging to another domain must be REFUSED, not silently
    /// matched against nothing — the caller has to be able to tell a typo from
    /// an empty result.
    #[test]
    fn a_predicate_from_the_wrong_domain_is_an_error() {
        let e = parse("sentences where tag NounSg").unwrap_err();
        assert!(e.message.contains("not a condition on sentences"), "{}", e.message);
        assert!(e.message.contains("valid"), "the error should list what IS allowed");
    }

    #[test]
    fn errors_name_the_problem() {
        assert!(parse("").unwrap_err().message.contains("empty query"));
        assert!(parse("nouns where tag X").unwrap_err().message.contains("unknown domain"));
        assert!(parse("words where tag").unwrap_err().message.contains("needs an argument"));
        assert!(parse("patterns where len > x").unwrap_err().message.contains("expected a number"));
        assert!(parse("words where tag NounSg limit x").unwrap_err().message.contains("number"));
    }

    #[test]
    fn a_bare_domain_is_a_valid_query() {
        let q = parse("patterns").unwrap();
        assert!(q.predicates.is_empty());
        assert_eq!(q.limit, None);
    }
}
