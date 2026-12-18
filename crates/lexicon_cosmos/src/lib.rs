//! Resolve locations from a replayable sequence of placement events.
//! The host supplies source IDs and keeps the original sentences.
pub mod navigation;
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
    pub fn apply(
        &mut self,
        item: &str,
        change: lexicon_semantica::SpatialChange<'_>,
        source: usize,
    ) {
        use lexicon_semantica::SpatialChange::*;
        match change {
            Placed { relation, target } => {
                self.place(item, relation, &target.to_lowercase(), source)
            }
            HeldBy(person) => self.place(item, "with", person, source),
            Unknown => self.detach(item),
        }
    }

    /// Follow containment to the current custodian. A surface or nearby
    /// object does not provide evidence of possession.
    pub fn holder(&self, item: &str) -> Option<&str> {
        let last = *self.location(item)?.last()?;
        (last.relation == "with").then_some(last.target.as_str())
    }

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

    /// Include containers that have not themselves been placed.
    pub fn entities(&self) -> impl Iterator<Item = &str> {
        self.positions
            .iter()
            .flat_map(|(item, step)| [item.as_str(), step.target.as_str()])
    }

    /// Count distinct tracked objects, including nested containers and their
    /// contents. A surface or a nearby object is not a container.
    pub fn contents(&self, container: &str) -> Option<Vec<&str>> {
        if !self.entities().any(|key| key == container)
            || (self.positions.contains_key(container) && self.location(container).is_none())
        {
            return None;
        }
        let mut items: Vec<_> = self
            .positions
            .keys()
            .filter(|key| {
                self.location(key).is_some_and(|path| {
                    path.iter().any(|step| {
                        matches!(step.relation.as_str(), "inside" | "in")
                            && step.target == container
                    })
                })
            })
            .map(String::as_str)
            .collect();
        items.sort_unstable();
        Some(items)
    }

    /// A move carries an item only along an uninterrupted containment path.
    /// Return the supporting placements, excluding the container's own location.
    pub fn carried_with(&self, item: &str, container: &str) -> Option<Vec<usize>> {
        let mut proof = Vec::new();
        for step in self.location(item)? {
            if !matches!(step.relation.as_str(), "in" | "inside") {
                break;
            }
            proof.push(step.source);
            if step.target == container {
                return Some(proof);
            }
        }
        None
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
    fn transfers_move_only_contained_objects() {
        use lexicon_semantica::SpatialChange::*;
        let mut w = World::default();
        w.place("coin", "in", "case", 0);
        w.place("case", "inside", "bag", 1);
        w.place("hat", "on", "bag", 2);
        w.apply("bag", HeldBy("Eli"), 3);
        assert_eq!(w.holder("coin"), Some("Eli"));
        assert_eq!(w.holder("hat"), None);
        w.apply("bag", HeldBy("Jo"), 4);
        assert_eq!(w.holder("coin"), Some("Jo"));
        assert_eq!(
            w.location("coin")
                .unwrap()
                .iter()
                .map(|s| s.source)
                .collect::<Vec<_>>(),
            [0, 1, 4]
        );
        w.apply("case", Unknown, 5);
        assert_eq!(w.holder("coin"), None);
        assert_eq!(w.holder("bag"), Some("Jo"));
    }

    #[test]
    fn nested_counts_do_not_include_surface_neighbors_or_past_placements() {
        let mut w = World::default();
        w.place("coin", "in", "case", 0);
        w.place("case", "inside", "bag", 1);
        w.place("cap", "on", "bag", 2);
        assert_eq!(w.contents("bag").unwrap(), ["case", "coin"]);
        w.place("coin", "in", "drawer", 3);
        assert_eq!(w.contents("bag").unwrap(), ["case"]);
        assert_eq!(w.contents("case").unwrap().len(), 0);
        assert!(w.contents("unknown").is_none());
        w.place("bag", "in", "case", 4);
        assert!(w.contents("bag").is_none());
    }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExposureRisk {
    Possible,
    Likely,
    Reduced,
}

/// Protection can reduce risk but never proves the object's condition.
pub fn exposure_risk(protected: Option<bool>, sustained: bool) -> ExposureRisk {
    match protected {
        Some(true) => ExposureRisk::Reduced,
        Some(false) if sustained => ExposureRisk::Likely,
        _ => ExposureRisk::Possible,
    }
}

/// Replay a passage for the narrator or a participant. Only explicit
/// absence hides an event. A return does not reveal past changes.
pub fn replay(graph: &lexicon_semantica::passage::PassageGraph, hidden: &[usize]) -> World {
    let mut world = World::default();
    for e in &graph.placements {
        if !hidden.contains(&e.source) {
            world.place(&e.item, e.relation, &e.target, e.source);
        }
    }
    world
}
