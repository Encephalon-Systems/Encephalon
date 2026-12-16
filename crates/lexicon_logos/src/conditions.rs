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
    /// Supersede direct assertions of either polarity. Keep independent
    /// rules so a disagreement with a derived conclusion remains visible.
    pub fn replace_fact(&mut self, fact: Literal, source: usize) {
        self.0
            .retain(|(needs, out, _)| !needs.is_empty() || out.key != fact.key);
        self.add(Vec::new(), fact, source);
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
    fn corrections_recompute_dependent_proofs() {
        let mut rules = Rules::default();
        let (a, b) = (lit("a"), lit("b"));
        rules.add(vec![], a.clone(), 0);
        rules.add(vec![a.clone()], b.clone(), 1);
        let mut branch = rules.clone();
        branch.replace_fact(
            Literal {
                positive: false,
                ..a
            },
            2,
        );
        assert_eq!(branch.prove(&b), Evidence::default());
        assert_eq!(rules.prove(&b).support, Some(vec![0, 1]));
        rules.replace_fact(
            Literal {
                positive: false,
                ..b.clone()
            },
            3,
        );
        let proof = rules.prove(&b);
        assert_eq!(proof.support, Some(vec![0, 1]));
        assert_eq!(proof.opposition, Some(vec![3]));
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
