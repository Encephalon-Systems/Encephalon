//! Conservative maintenance of stored assertions. No inference from timestamps.
use super::{Fact, FactStore, Relation};
use std::collections::HashMap;

fn opposite(r: &Relation) -> Option<Relation> {
    match r {
        Relation::Likes => Some(Relation::Dislikes),
        Relation::Dislikes => Some(Relation::Likes),
        Relation::IsA => Some(Relation::DistinctFrom),
        Relation::DistinctFrom => Some(Relation::IsA),
        _ => None,
    }
}

fn same(a: &Fact, b: &Fact) -> bool {
    a.subject == b.subject && a.relation == b.relation && a.object == b.object
}

impl FactStore {
    /// Preserve the strongest source record. Equal confidence favors the
    /// newer assertion. Never combine confidence from repeated statements.
    pub fn consolidate(&mut self) -> usize {
        let mut winners = HashMap::new();
        for (i, f) in self.facts.iter().enumerate() {
            let key = (&f.subject, &f.relation, &f.object);
            let best = winners.entry(key).or_insert(i);
            let prior = &self.facts[*best];
            if (f.confidence, f.learned_at) >= (prior.confidence, prior.learned_at) {
                *best = i;
            }
        }
        let count = self.facts.len() - winners.len();
        if count > 0 {
            let mut keep = vec![false; self.facts.len()];
            for i in winners.into_values() {
                keep[i] = true;
            }
            let mut flags = keep.into_iter();
            self.facts.retain(|_| flags.next().unwrap());
            self.reindex();
            self.dirty = true;
        }
        count
    }

    /// Return the first direct conflict in storage order. Keep independent
    /// preferences and multiple valid categories for the same subject.
    pub fn review_pair(&self) -> Option<[Fact; 2]> {
        let mut names = HashMap::new();
        let mut seen = HashMap::new();
        for f in &self.facts {
            if f.relation.is_functional() {
                let prior = *names.entry((&f.subject, &f.relation)).or_insert(f);
                if prior.object != f.object {
                    return Some([prior.clone(), f.clone()]);
                }
            } else if let Some(other) = opposite(&f.relation) {
                if let Some(&prior) = seen.get(&(&f.subject, other, &f.object)) {
                    let prior: &Fact = prior;
                    return Some([prior.clone(), f.clone()]);
                }
                seen.insert((&f.subject, f.relation.clone(), &f.object), f);
            }
        }
        None
    }

    /// Only resolve the exact pair previously displayed, including metadata.
    pub fn resolve_pair(&mut self, pair: &[Fact; 2], keep: usize) -> bool {
        if keep > 1 || self.review_pair().as_ref() != Some(pair) {
            return false;
        }
        self.facts.retain(|f| !same(f, &pair[1 - keep]));
        self.reindex();
        self.dirty = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_keep_strongest_then_newest_and_rebuild_index() {
        let mut old = Fact::new("Ada", Relation::Likes, "music");
        old.learned_at = 1;
        let mut recent = old.clone();
        recent.learned_at = 2;
        let mut weak = recent.clone().with_confidence(0.2);
        weak.learned_at = 3;
        let mut other = Fact::new("Ada", Relation::Likes, "art");
        other.learned_at = 0;
        let mut store = FactStore::from_facts(vec![old, other.clone(), recent.clone(), weak]);
        assert_eq!(store.consolidate(), 2);
        assert_eq!(store.recall("ada"), vec![&recent, &other]);
        assert!(store.is_dirty());
        store.mark_clean();
        assert_eq!(store.consolidate(), 0);
        assert!(!store.is_dirty());
        assert!(store.review_pair().is_none());
    }

    #[test]
    fn stale_reviews_cannot_remove_other_records() {
        let mut store = FactStore::from_facts(vec![
            Fact::new("finch", Relation::IsA, "bird"),
            Fact::new("finch", Relation::DistinctFrom, "bird"),
            Fact::naming("user", "Alice"),
            Fact::naming("user", "Morgan"),
        ]);
        let pair = store.review_pair().unwrap();
        assert!(store.resolve_pair(&pair, 0));
        assert!(!store.resolve_pair(&pair, 1));
        let names = store.review_pair().unwrap();
        assert!(store.resolve_pair(&names, 1));
        assert_eq!(store.recall("user")[0].object, "Morgan");
        assert_eq!(store.recall("finch")[0].relation, Relation::IsA);
    }
}
