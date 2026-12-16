//! Resolve locations from a replayable sequence of placement events.
//! The host supplies source IDs and keeps the original sentences.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Step {
    pub relation: String,
    pub target: String,
    pub source: usize,
}

#[derive(Default)]
pub struct World {
    positions: HashMap<String, Step>,
}

impl World {
    pub fn place(&mut self, item: &str, relation: &str, target: &str, source: usize) {
        self.positions.insert(
            item.into(),
            Step {
                relation: relation.into(),
                target: target.into(),
                source,
            },
        );
    }

    /// A pickup or handoff invalidates the previous physical location.
    pub fn detach(&mut self, item: &str) {
        self.positions.remove(item);
    }

    /// Only containment travels with its parent. A book under a bag
    /// does not move when the bag is carried away. Reject circular paths.
    pub fn location<'a>(&'a self, item: &str) -> Option<Vec<&'a Step>> {
        let mut seen = HashSet::new();
        let mut path = Vec::new();
        let mut current = item;
        while let Some(step) = self.positions.get(current) {
            if !seen.insert(current) || seen.contains(step.target.as_str()) {
                return None;
            }
            path.push(step);
            if !matches!(step.relation.as_str(), "inside" | "in") {
                break;
            }
            current = &step.target;
        }
        (!path.is_empty()).then_some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_containment_propagates_and_latest_location_wins() {
        let mut world = World::default();
        world.place("key", "in", "bag", 0);
        world.place("book", "under", "bag", 1);
        world.place("bag", "at", "school", 2);
        world.place("bag", "at", "home", 3);
        assert_eq!(
            world
                .location("key")
                .unwrap()
                .iter()
                .map(|s| s.source)
                .collect::<Vec<_>>(),
            [0, 3]
        );
        assert_eq!(world.location("book").unwrap().len(), 1);
        world.place("bag", "in", "key", 4);
        assert!(world.location("key").is_none());
        world.detach("bag");
        assert_eq!(world.location("key").unwrap().len(), 1);
    }
}
