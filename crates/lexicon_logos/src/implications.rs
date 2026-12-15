//! Passage-local implications. Evidence IDs refer to the caller's source
//! statements. Only positive membership propagates to a broader class.
use std::collections::{HashMap, VecDeque};

#[derive(Default)]
pub struct Implications {
    parents: HashMap<String, Vec<(String, usize)>>,
    conclusions: HashMap<String, Vec<(bool, usize)>>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Evidence {
    pub support: Option<Vec<usize>>,
    pub opposition: Option<Vec<usize>>,
}

impl Evidence {
    pub fn record(&mut self, supports: bool, path: Vec<usize>) {
        let slot = if supports {
            &mut self.support
        } else {
            &mut self.opposition
        };
        if slot.as_ref().is_none_or(|old| old.len() > path.len()) {
            *slot = Some(path);
        }
    }
}

impl Implications {
    pub fn include(&mut self, child: &str, parent: String, source: usize) {
        self.parents
            .entry(child.into())
            .or_default()
            .push((parent, source));
    }

    pub fn conclude(&mut self, class: &str, supports: bool, source: usize) {
        self.conclusions
            .entry(class.into())
            .or_default()
            .push((supports, source));
    }

    /// Breadth-first search keeps the shortest justification for each side.
    /// A cycle adds no evidence and cannot cause an infinite proof.
    pub fn infer<'a>(
        &'a self,
        memberships: impl IntoIterator<Item = (&'a str, usize)>,
    ) -> Evidence {
        let mut result = Evidence::default();
        let mut queue = VecDeque::new();
        let mut visited = HashMap::new();
        for (kind, source) in memberships {
            if let std::collections::hash_map::Entry::Vacant(slot) = visited.entry(kind) {
                slot.insert((None, source));
                queue.push_back(kind);
            }
        }
        while let Some(kind) = queue.pop_front() {
            for &(supports, source) in self.conclusions.get(kind).into_iter().flatten() {
                if (if supports {
                    &result.support
                } else {
                    &result.opposition
                })
                .is_some()
                {
                    continue;
                }
                let mut proof = vec![source];
                let mut cursor = Some(kind);
                while let Some(node) = cursor {
                    let (previous, id) = visited[node];
                    proof.push(id);
                    cursor = previous;
                }
                proof.reverse();
                result.record(supports, proof);
            }
            for (parent, source) in self.parents.get(kind).into_iter().flatten() {
                if let std::collections::hash_map::Entry::Vacant(slot) =
                    visited.entry(parent.as_str())
                {
                    slot.insert((Some(kind), *source));
                    queue.push_back(parent);
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycles_and_multiple_paths_preserve_both_sides() {
        let mut rules = Implications::default();
        rules.include("a", "b".into(), 1);
        rules.include("b", "a".into(), 2);
        rules.include("b", "c".into(), 3);
        rules.include("a", "c".into(), 4);
        rules.conclude("c", true, 5);
        rules.conclude("b", false, 6);
        let proof = rules.infer([("a", 0)]);
        assert_eq!(proof.support, Some(vec![0, 4, 5]));
        assert_eq!(proof.opposition, Some(vec![0, 1, 6]));
        assert_eq!(rules.infer([("c", 0)]).opposition, None);
        assert_eq!(rules.infer([("d", 0)]), Evidence::default());
    }
}
