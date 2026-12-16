//! Forward chaining over ground literals. Evidence indexes belong to the
//! caller. Lack of support is unknown. Only explicit negation proves a denial.
use crate::implications::Evidence;
use std::collections::HashMap;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Literal {
    pub key: String,
    pub positive: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Rules(Vec<(Vec<Literal>, Literal, usize)>);

impl Rules {
    /// An empty list of requirements represents an asserted fact.
    pub fn add(&mut self, requirements: Vec<Literal>, result: Literal, source: usize) {
        self.0.push((requirements, result, source));
    }
    pub fn mentions(&self, key: &str) -> bool {
        self.0
            .iter()
            .any(|(needs, out, _)| out.key == key || needs.iter().any(|n| n.key == key))
    }
    /// Only install new or strictly shorter proofs. Cycles without a seed
    /// derive nothing. A contradiction does not entail unrelated conclusions.
    pub fn prove(&self, target: &Literal) -> Evidence {
        let mut known: HashMap<&Literal, Vec<usize>> = HashMap::new();
        loop {
            let mut changed = false;
            for (needs, out, id) in &self.0 {
                if !needs.iter().all(|n| known.contains_key(n)) {
                    continue;
                }
                let mut path = Vec::new();
                for n in needs {
                    for &i in &known[n] {
                        if !path.contains(&i) {
                            path.push(i);
                        }
                    }
                }
                if path.contains(id) {
                    continue;
                }
                path.push(*id);
                if known.get(out).is_none_or(|old| path.len() < old.len()) {
                    known.insert(out, path);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut e = Evidence::default();
        for (literal, proof) in known {
            if literal.key == target.key {
                e.record(literal.positive == target.positive, proof);
            }
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lit(k: &str) -> Literal {
        Literal {
            key: k.into(),
            positive: true,
        }
    }
    #[test]
    fn conjunctions_cycles_and_conflict() {
        let (a, b, c) = (lit("a"), lit("b"), lit("c"));
        let mut r = Rules::default();
        r.add(vec![a.clone(), b.clone()], c.clone(), 0);
        r.add(vec![c.clone()], a.clone(), 1);
        r.add(vec![], b, 2);
        assert_eq!(r.prove(&c), Evidence::default());
        r.add(vec![], a, 3);
        r.add(
            vec![],
            Literal {
                positive: false,
                ..c.clone()
            },
            4,
        );
        let e = r.prove(&c);
        assert_eq!(e.support, Some(vec![3, 2, 0]));
        assert_eq!(e.opposition, Some(vec![4]));
        assert_eq!(r.prove(&lit("unrelated")), Evidence::default());
    }
}
