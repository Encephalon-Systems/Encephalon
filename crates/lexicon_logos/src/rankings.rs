//! Strict orderings over named entities. The caller chooses property IDs
//! and supplies evidence for each assertion. Properties are independent.
use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub enum Ranking<'a> {
    Known { winner: &'a str, evidence: String },
    Conflict(String),
    Unknown,
}

#[derive(Clone, Debug)]
struct Edge {
    axis: usize,
    high: usize,
    low: usize,
    source: String,
}

#[derive(Clone, Debug, Default)]
pub struct Rankings {
    names: Vec<String>,
    edges: Vec<Edge>,
}

impl Rankings {
    pub fn name(&self, value: &str) -> Option<&str> {
        self.index(value).map(|i| self.names[i].as_str())
    }
    fn index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n.eq_ignore_ascii_case(name))
    }

    fn participant(&mut self, name: &str) -> usize {
        self.index(name).unwrap_or_else(|| {
            self.names.push(name.to_owned());
            self.names.len() - 1
        })
    }

    pub fn record(&mut self, axis: usize, greater: &str, lesser: &str, source: String) {
        let high = self.participant(greater);
        let low = self.participant(lesser);
        self.edges.push(Edge {
            axis,
            high,
            low,
            source,
        });
    }

    // Return the shortest chain of original sentences. A path back to
    // the starting point must contain at least one edge to count as a cycle.
    fn path(&self, axis: usize, start: usize, end: usize) -> Option<Vec<usize>> {
        let mut queue = VecDeque::from([start]);
        let mut prev: Vec<Option<usize>> = vec![None; self.names.len()];
        while let Some(node) = queue.pop_front() {
            for (i, e) in self.edges.iter().enumerate() {
                if e.axis != axis || e.high != node || prev[e.low].is_some() {
                    continue;
                }
                prev[e.low] = Some(i);
                if e.low == end {
                    let mut proof = vec![i];
                    let mut from = node;
                    while from != start {
                        let step = prev[from]?;
                        proof.push(step);
                        from = self.edges[step].high;
                    }
                    proof.reverse();
                    return Some(proof);
                }
                queue.push_back(e.low);
            }
        }
        None
    }

    fn explain(&self, proof: &[usize]) -> String {
        proof
            .iter()
            .map(|&i| self.edges[i].source.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Select the greatest (or least when reversed) among a pair or
    /// the entire group. Never invent an order between unrelated entities.
    pub fn rank(&self, axis: usize, inverse: bool, pair: Option<(&str, &str)>) -> Ranking<'_> {
        for i in 0..self.names.len() {
            if let Some(proof) = self.path(axis, i, i) {
                return Ranking::Conflict(self.explain(&proof));
            }
        }
        if let Some((left, right)) = pair {
            let (Some(a), Some(b)) = (self.index(left), self.index(right)) else {
                return Ranking::Unknown;
            };
            for (high, low) in [(a, b), (b, a)] {
                if let Some(path) = self.path(axis, high, low) {
                    return Ranking::Known {
                        winner: &self.names[if inverse { low } else { high }],
                        evidence: self.explain(&path),
                    };
                }
            }
            return Ranking::Unknown;
        }
        // In a finite acyclic order a unique source (sink) reaches every
        // other vertex (is reachable from all). Include isolated people.
        let candidates: Vec<_> = (0..self.names.len())
            .filter(|&i| {
                !self
                    .edges
                    .iter()
                    .any(|e| e.axis == axis && (if inverse { e.high } else { e.low }) == i)
            })
            .collect();
        let [winner] = candidates.as_slice() else {
            return Ranking::Unknown;
        };
        let evidence = self
            .edges
            .iter()
            .filter(|e| e.axis == axis)
            .map(|e| e.source.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        Ranking::Known {
            winner: &self.names[*winner],
            evidence,
        }
    }
}
