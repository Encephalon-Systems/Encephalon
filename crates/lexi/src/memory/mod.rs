// src/memory/ - Long-term memory: facts that survive a restart.
//
// Everything else Lexi knows is either SHIPPED (the lexicon, the thesaurus,
// src/science, src/math) or PER-SESSION (answer::Context, which tracks the
// current topic and evaporates when the process exits). Nothing in the engine
// remembered anything a user said the next time it started.
//
// This module is that missing layer: a small, disk-backed store of
// subject-relation-object facts, indexed by subject, that Lexi can write to
// during a conversation and read back in the next one.
//
// DESIGN NOTES
//
// * Hand-rolled serialization. The crate has no serde dependency and the ML
//   stack is quarantined behind a feature, so pulling one in for this would be
//   a real cost for a format this simple. store.rs writes tab-separated lines
//   with a version header, in the same spirit as the hand-written postcard
//   recorders in src/ml.
//
// * Facts, not strings. A remembered fact is structured, so recall can answer
//   "what do you know about X?" and conflict detection can notice that a
//   single-valued relation is being overwritten. Storing raw utterances would
//   make both impossible.
//
// * FUNCTIONAL relations are single-valued: a person has one name, so learning
//   a new one REPLACES rather than accumulates. Everything else accumulates,
//   because a thing can perfectly well be liked and disliked, or be several
//   kinds of thing at once.
//
// * Confidence is carried but never invented. A caller that knows how sure it
//   is says so; the default is 1.0 for a directly asserted fact.

mod store;

pub use store::{load, save, save_markdown, SaveReport, StoreError, MAX_SAVE_BYTES};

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
        format!("{} {} {}", self.subject, self.relation.phrase(), self.object)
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

/// A disk-backed set of facts, indexed by subject.
#[derive(Debug, Clone, Default)]
pub struct LongTermMemory {
    pub(crate) agenda: lexicon_chronos::Agenda,
    pub(crate) checkpoint: crate::answer::Checkpoint,
    pub(crate) episodes: Vec<crate::answer::events::Event>,
    facts: Vec<Fact>,
    /// subject → indices into `facts`. Rebuilt on load and maintained on write.
    index: HashMap<String, Vec<usize>>,
    /// True when there are changes not yet written to disk.
    dirty: bool,
}

impl LongTermMemory {
    pub fn has_conversation(&self) -> bool {
        self.checkpoint != Default::default() || !self.agenda.plans().is_empty()
    }

    pub(crate) fn set_conversation(
        &mut self,
        records: &[crate::answer::events::Event],
        checkpoint: &crate::answer::Checkpoint,
        agenda: &lexicon_chronos::Agenda,
    ) {
        if &self.agenda != agenda {
            self.agenda = agenda.clone();
            self.dirty = true;
        }
        if &self.checkpoint != checkpoint {
            self.checkpoint = checkpoint.clone();
            self.dirty = true;
        }
        if self.episodes != records {
            self.episodes = records.to_vec();
            self.dirty = true;
        }
    }

    pub fn event_count(&self) -> usize {
        self.episodes.len()
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Build from facts already in hand (used by the loader and by tests).
    pub fn from_facts(facts: Vec<Fact>) -> Self {
        let mut m = Self { facts, ..Self::default() };
        m.reindex();
        m
    }

    fn reindex(&mut self) {
        self.index.clear();
        for (i, f) in self.facts.iter().enumerate() {
            self.index.entry(f.subject.clone()).or_default().push(i);
        }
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
            if let Some(pos) = self.facts.iter().position(|f| {
                f.subject == fact.subject && f.relation == fact.relation
            }) {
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
        self.facts
            .iter()
            .find(|f| f.subject == fact.subject && f.relation == fact.relation && f.object != fact.object)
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

    /// Mark the store as matching what is on disk (called after a save).
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }
}

impl lexicon_logos::KnowledgeSource for LongTermMemory {
    fn has_subject(&self, subject: &str) -> bool {
        self.index.contains_key(&subject.trim().to_lowercase())
    }

    fn edges(&self) -> impl Iterator<Item = (&str, lexicon_logos::Edge, &str)> {
        use lexicon_logos::Edge;
        self.facts().iter().filter_map(|f| {
            let edge = match f.relation {
                Relation::IsA => Edge::IsA,
                Relation::PartOf => Edge::PartOf,
                Relation::HasProperty => Edge::HasProperty,
                Relation::DistinctFrom => Edge::DistinctFrom,
                _ => return None,
            };
            Some((f.subject.as_str(), edge, f.object.as_str()))
        })
    }
}
