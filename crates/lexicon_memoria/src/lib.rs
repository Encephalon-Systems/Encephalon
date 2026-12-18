//! Semantic facts with subject indexing, confidence and functional replacement.
//! The host owns persistence and the lifetime of the conversation.

pub mod lessons;
mod review;
use std::collections::HashMap;

/// The relations Lexi can learn from a conversation.
///
/// Deliberately small and closed apart from `Other`, so recall and conflict
/// detection can reason about relations rather than matching strings.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Relation {
    /// "a dog is an animal", "Joey is a programmer"
    IsA,
    /// "the sky is blue", "coffee is bitter"
    HasProperty,
    /// "a wheel is part of a car"
    PartOf,
    Likes,
    Dislikes,
    /// "my name is Joey" — single-valued; see `is_functional`.
    HasName,
    /// "a dog is not a cat" — a NEGATIVE fact, asserting exclusivity. The only
    /// relation here whose content is what does NOT hold, which is why the
    /// concept graph maps it to a constraint (`Edge::DistinctFrom`) rather than
    /// to a walkable edge: it connects nothing.
    DistinctFrom,
    /// Anything the closed set does not cover, kept verbatim.
    Other(String),
}

impl Relation {
    /// A functional relation holds at most ONE object per subject, so learning
    /// a new value replaces the old rather than adding to it.
    pub fn is_functional(&self) -> bool {
        matches!(self, Relation::HasName)
    }

    pub fn as_str(&self) -> &str {
        match self {
            Relation::IsA => "is_a",
            Relation::HasProperty => "has_property",
            Relation::PartOf => "part_of",
            Relation::Likes => "likes",
            Relation::Dislikes => "dislikes",
            Relation::HasName => "has_name",
            Relation::DistinctFrom => "distinct_from",
            Relation::Other(s) => s,
        }
    }

    pub fn parse(s: &str) -> Relation {
        match s {
            "is_a" => Relation::IsA,
            "has_property" => Relation::HasProperty,
            "part_of" => Relation::PartOf,
            "likes" => Relation::Likes,
            "dislikes" => Relation::Dislikes,
            "has_name" => Relation::HasName,
            "distinct_from" => Relation::DistinctFrom,
            other => Relation::Other(other.to_string()),
        }
    }

    /// How the relation reads back in a sentence ("a dog IS AN animal").
    pub fn phrase(&self) -> &str {
        match self {
            Relation::IsA => "is a",
            Relation::HasProperty => "is",
            Relation::PartOf => "is part of",
            Relation::Likes => "likes",
            Relation::Dislikes => "dislikes",
            Relation::HasName => "is named",
            Relation::DistinctFrom => "is not a",
            Relation::Other(s) => s,
        }
    }
}

/// One remembered fact.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fact {
    pub subject: String,
    pub relation: Relation,
    pub object: String,
    /// 0.0..=1.0. A directly asserted fact is 1.0; an inferred one should say
    /// how sure it is.
    pub confidence: f32,
    /// Unix seconds, so the store can be read and diffed by hand.
    pub learned_at: i64,
}

impl Fact {
    /// A directly asserted fact, learned now.
    pub fn new(subject: &str, relation: Relation, object: &str) -> Self {
        Self {
            subject: subject.trim().to_lowercase(),
            relation,
            object: object.trim().to_lowercase(),
            confidence: 1.0,
            learned_at: now_secs(),
        }
    }

    /// A naming fact, preserving the NAME's capitalisation.
    ///
    /// `new` lowercases both endpoints, which is right for concepts — casing
    /// must not split "Dog" from "dog" — but wrong for a person's name, which
    /// is a value to be repeated back, not a key to be matched. The subject is
    /// still normalised so lookup behaves.
    pub fn naming(subject: &str, name: &str) -> Self {
        Self {
            subject: subject.trim().to_lowercase(),
            relation: Relation::HasName,
            object: name.trim().to_string(),
            confidence: 1.0,
            learned_at: now_secs(),
        }
    }

    pub fn with_confidence(mut self, c: f32) -> Self {
        self.confidence = c.clamp(0.0, 1.0);
        self
    }

    /// Render as a sentence Lexi can say back.
    pub fn to_sentence(&self) -> String {
        format!(
            "{} {} {}",
            self.subject,
            self.relation.phrase(),
            self.object
        )
    }
}

fn now_secs() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// What happened when a fact was offered to the store.
#[derive(Debug, Clone, PartialEq)]
pub enum Learned {
    /// New information.
    Stored,
    /// Already held, verbatim — nothing changed.
    AlreadyKnown,
    /// A functional relation was updated; the previous value is returned so a
    /// caller can say "I thought your name was X".
    Updated(Box<Fact>),
}

#[derive(Debug, Clone, Default)]
pub struct FactStore {
    facts: Vec<Fact>,
    /// subject → indices into `facts`. Rebuilt on load and maintained on write.
    index: HashMap<String, Vec<usize>>,
    /// True when there are changes not yet written to disk.
    dirty: bool,
}

impl FactStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build from facts already in hand (used by the loader and by tests).
    pub fn from_facts(facts: Vec<Fact>) -> Self {
        let mut m = Self {
            facts,
            ..Self::default()
        };
        m.reindex();
        m
    }

    fn reindex(&mut self) {
        self.index.clear();
        for (i, f) in self.facts.iter().enumerate() {
            self.index.entry(f.subject.clone()).or_default().push(i);
        }
    }

    pub fn has_subject(&self, subject: &str) -> bool {
        self.index.contains_key(&subject.trim().to_lowercase())
    }

    pub fn len(&self) -> usize {
        self.facts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// Learn a fact. Duplicates are ignored; a functional relation replaces.
    pub fn remember(&mut self, fact: Fact) -> Learned {
        if let Some(existing) = self
            .recall(&fact.subject)
            .into_iter()
            .find(|f| f.relation == fact.relation && f.object == fact.object)
        {
            let _ = existing;
            return Learned::AlreadyKnown;
        }

        if fact.relation.is_functional() {
            if let Some(pos) = self
                .facts
                .iter()
                .position(|f| f.subject == fact.subject && f.relation == fact.relation)
            {
                let old = self.facts[pos].clone();
                self.facts[pos] = fact;
                self.dirty = true;
                self.reindex();
                return Learned::Updated(Box::new(old));
            }
        }

        self.index
            .entry(fact.subject.clone())
            .or_default()
            .push(self.facts.len());
        self.facts.push(fact);
        self.dirty = true;
        Learned::Stored
    }

    /// Everything known about a subject, most recently learned first.
    pub fn recall(&self, subject: &str) -> Vec<&Fact> {
        let key = subject.trim().to_lowercase();
        let mut out: Vec<&Fact> = self
            .index
            .get(&key)
            .map(|ids| ids.iter().filter_map(|&i| self.facts.get(i)).collect())
            .unwrap_or_default();
        out.sort_by(|a, b| b.learned_at.cmp(&a.learned_at));
        out
    }

    /// Everything known about a subject under one relation.
    pub fn recall_relation(&self, subject: &str, relation: &Relation) -> Vec<&Fact> {
        self.recall(subject)
            .into_iter()
            .filter(|f| &f.relation == relation)
            .collect()
    }

    /// The single value of a functional relation, if known.
    pub fn recall_one(&self, subject: &str, relation: &Relation) -> Option<&Fact> {
        self.recall_relation(subject, relation).into_iter().next()
    }

    /// Subjects mentioning `object` anywhere — the reverse index, computed on
    /// demand because it is asked for far less often than forward recall.
    pub fn recall_by_object(&self, object: &str) -> Vec<&Fact> {
        let key = object.trim().to_lowercase();
        self.facts.iter().filter(|f| f.object == key).collect()
    }

    /// Would this fact conflict with something already held? Only functional
    /// relations can conflict: everything else legitimately accumulates.
    pub fn conflict(&self, fact: &Fact) -> Option<&Fact> {
        if !fact.relation.is_functional() {
            return None;
        }
        self.facts.iter().find(|f| {
            f.subject == fact.subject && f.relation == fact.relation && f.object != fact.object
        })
    }

    /// Drop everything known about a subject. Returns how many facts went.
    pub fn forget(&mut self, subject: &str) -> usize {
        let key = subject.trim().to_lowercase();
        let before = self.facts.len();
        self.facts.retain(|f| f.subject != key);
        let removed = before - self.facts.len();
        if removed > 0 {
            self.dirty = true;
            self.reindex();
        }
        removed
    }

    /// Forget one relation of one subject ("where the user is from"), keeping
    /// everything else known about it. Returns how many facts went.
    pub fn forget_relation(&mut self, subject: &str, relation: &Relation) -> usize {
        let key = subject.trim().to_lowercase();
        let before = self.facts.len();
        self.facts.retain(|f| !(f.subject == key && f.relation == *relation));
        let removed = before - self.facts.len();
        if removed > 0 {
            self.dirty = true;
            self.reindex();
        }
        removed
    }

    /// Mark the store as matching what is on disk (called after a save).
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuilding_preserves_replacements_confidence_and_forgetting() {
        let mut store = FactStore::new();
        let old = Fact::naming("user", "Ana");
        store.remember(old.clone());
        let new = Fact::naming("user", "Anya");
        assert_eq!(store.conflict(&new), Some(&old));
        assert_eq!(store.remember(new.clone()), Learned::Updated(Box::new(old)));
        store.remember(Fact::new("fern", Relation::IsA, "plant").with_confidence(0.8));
        let mut rebuilt = FactStore::from_facts(store.facts().to_vec());
        assert!(!rebuilt.is_dirty());
        assert_eq!(rebuilt.recall("USER"), vec![&new]);
        assert_eq!(rebuilt.forget("user"), 1);
        assert!(rebuilt.is_dirty());
        assert!(!rebuilt.has_subject("user"));
        assert_eq!(rebuilt.recall("fern")[0].confidence, 0.8);
    }
}

/// Rank complete keyword matches by proximity. Keep ties for clarification.
pub fn episode_matches(query: &str, summaries: impl Iterator<Item = String>) -> Vec<usize> {
    let keys: Vec<_> = query
        .split_whitespace()
        .filter(|w| !matches!(*w, "a" | "an" | "the" | "and" | "about"))
        .collect();
    if keys.is_empty() || keys.len() > 12 {
        return vec![];
    }
    let mut best = usize::MAX;
    let mut ids = Vec::new();
    for (id, text) in summaries.enumerate() {
        let text = text.to_lowercase();
        let mut last = vec![None; keys.len()];
        let mut width = usize::MAX;
        for (pos, word) in text.split_whitespace().enumerate() {
            for (i, key) in keys.iter().enumerate() {
                if word == *key {
                    last[i] = Some(pos);
                }
            }
            if let Some(Some(start)) = last.iter().min() {
                width = width.min(pos - start + 1);
            }
        }
        if width == usize::MAX {
            continue;
        }
        if width < best {
            ids.clear();
            best = width;
        }
        if width == best {
            ids.push(id);
        }
    }
    ids
}

#[test]
fn event_ranking_keeps_ties_and_requires_all_terms() {
    let records = || {
        [
            "Mia gave Tom a coin",
            "Tom gave Mia a coin",
            "Jo gave Mia a coin",
        ]
        .into_iter()
        .map(str::to_owned)
    };
    assert_eq!(episode_matches("mia and coin", records()), [1, 2]);
    assert_eq!(episode_matches("mia tom coin", records()), [0, 1]);
    assert!(episode_matches("mia pearl", records()).is_empty());
}
