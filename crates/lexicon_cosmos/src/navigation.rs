//! A local map. A door change affects current travel, not absent witnesses.
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Debug, Default)]
pub struct Map {
    links: BTreeMap<(String, String), Door>,
}

#[derive(Clone, Debug, Default)]
struct Door {
    open: bool,
    observations: BTreeMap<String, bool>,
}

fn pair(a: &str, b: &str) -> (String, String) {
    if a < b {
        (a.into(), b.into())
    } else {
        (b.into(), a.into())
    }
}

impl Map {
    pub fn update(&mut self, a: &str, b: &str, open: bool, witness: Option<&str>) -> bool {
        let key = pair(a, b);
        if a == b || (self.links.len() >= 64 && !self.links.contains_key(&key)) {
            return false;
        }
        let door = self.links.entry(key).or_default();
        if let Some(person) = witness {
            if door.observations.len() >= 32 && !door.observations.contains_key(person) {
                return false;
            }
            door.observations.insert(person.into(), open);
        }
        door.open = open;
        true
    }

    pub fn state(&self, a: &str, b: &str, witness: Option<&str>) -> Option<bool> {
        let door = self.links.get(&pair(a, b))?;
        match witness {
            None => Some(door.open),
            Some(person) => door.observations.get(person).copied(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    /// Fewest traversable links. BTreeMap order breaks ties consistently.
    pub fn route(&self, start: &str, end: &str) -> Option<Vec<String>> {
        if !self.links.keys().any(|(a, b)| a == start || b == start) {
            return None;
        }
        let mut queue = VecDeque::from([start]);
        let mut prev = BTreeMap::from([(start, None)]);
        while let Some(room) = queue.pop_front() {
            if room == end {
                let mut path = vec![room.to_owned()];
                let mut current = room;
                while let Some(before) = prev[current] {
                    current = before;
                    path.push(current.to_owned());
                }
                path.reverse();
                return Some(path);
            }
            for ((a, b), door) in &self.links {
                if !door.open {
                    continue;
                }
                let next = if room == a {
                    b.as_str()
                } else if room == b {
                    a.as_str()
                } else {
                    continue;
                };
                if let std::collections::btree_map::Entry::Vacant(slot) = prev.entry(next) {
                    slot.insert(Some(room));
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

#[test]
fn routes_use_current_state_and_observations_survive_changes() {
    let mut m = Map::default();
    assert!(m.update("a", "b", true, None));
    m.update("b", "c", true, None);
    m.update("c", "a", true, Some("ada"));
    assert_eq!(m.route("a", "c").unwrap(), ["a", "c"]);
    m.update("a", "c", false, None);
    assert_eq!(m.route("c", "a").unwrap(), ["c", "b", "a"]);
    assert_eq!(m.state("c", "a", Some("ada")), Some(true));
    assert_eq!(m.state("c", "a", None), Some(false));
    assert_eq!(m.state("c", "a", Some("sam")), None);
    m.update("a", "b", false, None);
    assert!(m.route("c", "a").is_none());
}
