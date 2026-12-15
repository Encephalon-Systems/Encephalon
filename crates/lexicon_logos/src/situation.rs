//! Reasoning over a temporary situation. Observations, beliefs, goals and
//! explanations remain distinct so a hypothesis never becomes a premise.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, Default)]
pub struct World {
    present: BTreeSet<String>,
    actual: BTreeMap<String, String>,
    beliefs: BTreeMap<(String, String), String>,
    intentions: BTreeMap<String, String>,
}
impl World {
    /// Arriving does not reveal the contents of a closed container.
    pub fn enter(&mut self, person: &str) {
        self.present.insert(person.into());
    }
    pub fn leave(&mut self, person: &str) {
        self.present.remove(person);
    }
    pub fn intend(&mut self, person: &str, goal: &str) {
        self.intentions.insert(person.into(), goal.into());
    }
    pub fn intention(&self, person: &str) -> Option<&str> {
        self.intentions.get(person).map(String::as_str)
    }
    pub fn place(&mut self, actor: &str, item: &str, location: &str) {
        self.enter(actor);
        self.actual.insert(item.into(), location.into());
        for witness in &self.present {
            self.beliefs
                .insert((witness.clone(), item.into()), location.into());
        }
    }
    /// A report changes the listener's belief, not the physical world.
    pub fn report(&mut self, listener: &str, item: &str, location: &str) {
        self.beliefs
            .insert((listener.into(), item.into()), location.into());
    }
    pub fn location(&self, item: &str) -> Option<&str> {
        self.actual.get(item).map(String::as_str)
    }
    pub fn belief(&self, person: &str, item: &str) -> Option<&str> {
        self.beliefs
            .get(&(person.into(), item.into()))
            .map(String::as_str)
    }
}

/// A directed edge is admissible only when a cause was asserted explicitly.
#[derive(Clone, Debug, Default)]
pub struct Causes(Vec<(String, String)>);
impl Causes {
    pub fn record(&mut self, cause: &str, effect: &str) {
        self.0.push((cause.into(), effect.into()));
    }
    pub fn related(&self, event: &str, forward: bool, transitive: bool) -> Vec<&str> {
        let mut found = Vec::new();
        let mut queue = VecDeque::from([event]);
        let mut seen = BTreeSet::from([event]);
        while let Some(current) = queue.pop_front() {
            for (a, b) in &self.0 {
                let (start, end) = if forward { (a, b) } else { (b, a) };
                if start == current && seen.insert(end.as_str()) {
                    found.push(end.as_str());
                    if transitive {
                        queue.push_back(end);
                    }
                }
            }
        }
        found
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Select only candidates supported by independent clues. Preserve ties.
/// Contradictory evidence vetoes a candidate even when other clues match.
#[derive(Clone, Debug)]
pub struct Hypothesis<T> {
    pub conclusion: T,
    pub clues: BTreeSet<String>,
    pub contradicted: bool,
}
pub fn best<T>(mut candidates: Vec<Hypothesis<T>>) -> Vec<Hypothesis<T>> {
    candidates.retain(|h| !h.contradicted && h.clues.len() >= 2);
    let max = candidates.iter().map(|h| h.clues.len()).max().unwrap_or(0);
    candidates.retain(|h| h.clues.len() == max);
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_are_not_events() {
        let mut w = World::default();
        w.enter("a");
        w.place("b", "x", "box");
        w.leave("a");
        w.place("b", "x", "desk");
        w.enter("a");
        assert_eq!(w.belief("a", "x"), Some("box"));
        w.report("a", "x", "drawer");
        assert_eq!(w.location("x"), Some("desk"));
        assert_eq!(w.belief("a", "x"), Some("drawer"));
        assert_eq!(w.belief("b", "x"), Some("desk"));
    }
    #[test]
    fn cycles_terminate_and_never_prove_self_causation() {
        let mut g = Causes::default();
        g.record("x", "y");
        g.record("y", "z");
        g.record("z", "x");
        assert_eq!(g.related("x", false, true), ["z", "y"]);
        assert_eq!(g.related("x", true, false), ["y"]);
    }
    #[test]
    fn weak_or_contradicted_guesses_do_not_win() {
        let candidate = |n, neg| Hypothesis {
            conclusion: n,
            clues: (0..n).map(|i| i.to_string()).collect(),
            contradicted: neg,
        };
        let result = best(vec![
            candidate(1, false),
            candidate(3, true),
            candidate(2, false),
            candidate(2, false),
        ]);
        assert_eq!(result.len(), 2);
    }
}
