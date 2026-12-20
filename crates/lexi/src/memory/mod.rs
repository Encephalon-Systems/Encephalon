//! Lexi's profile combines Memoria facts with the conversation checkpoint,
//! event history and Chronos agenda. Older profiles load with an empty lesson notebook.

mod store;

pub use store::{MAX_SAVE_BYTES, SaveReport, StoreError, load, save, save_markdown};

use lexicon_memoria::FactStore;
pub use lexicon_memoria::{Fact, Learned, Relation};

/// Explicit snapshots only. Never replay arbitrary user turns on load.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Thread {
    pub records: Vec<crate::answer::events::Event>,
    pub checkpoint: crate::answer::Checkpoint,
    pub agenda: lexicon_chronos::Agenda,
    pub passage: Option<String>,
    // Stored separately so the v6 thread encoding remains readable.
    #[serde(skip)]
    pub pending_handoff: Option<String>,
    pub topic: Option<String>,
}
impl Thread {
    pub fn valid(&self) -> bool {
        self.records.len() <= 32
            && self.checkpoint.valid(self.records.len())
            && self.agenda.valid()
            && self.passage.as_ref().is_none_or(|s| s.len() <= crate::answer::MAX_PASSAGE)
            && self.pending_handoff.as_ref().is_none_or(|q| {
                self.passage.is_some() && q.len() <= 256 && !q.chars().any(char::is_control)
                    && (q.starts_with("who ") || q.starts_with("when did "))
            })
            && self.topic.as_ref().is_none_or(|s| s.len() <= 256)
    }
}

/// A disk-backed set of facts, indexed by subject.
#[derive(Debug, Clone, Default)]
pub struct LongTermMemory {
    pub(crate) agenda: lexicon_chronos::Agenda,
    pub(crate) checkpoint: crate::answer::Checkpoint,
    pub(crate) episodes: Vec<crate::answer::events::Event>,
    pub(crate) lessons: lexicon_memoria::lessons::Notebook,
    pub(crate) threads: std::collections::BTreeMap<String, Thread>,
    pub(crate) semantic: FactStore,
    dirty: bool,
}

impl LongTermMemory {
    pub(crate) fn set_thread(&mut self, name: &str, value: Option<Thread>) -> bool {
        if let Some(snapshot) = value {
            if !snapshot.valid() || (self.threads.len() >= 4 && !self.threads.contains_key(name)) {
                return false;
            }
            self.threads.insert(name.into(), snapshot);
        } else if self.threads.remove(name).is_none() {
            return false;
        }
        self.dirty = true;
        true
    }
    pub fn lessons(&self) -> &lexicon_memoria::lessons::Notebook {
        &self.lessons
    }

    pub fn has_conversation(&self) -> bool {
        !self.threads.is_empty()
            || self.checkpoint != Default::default()
            || !self.agenda.plans().is_empty()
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

    pub fn from_facts(facts: Vec<Fact>) -> Self {
        Self {
            semantic: FactStore::from_facts(facts),
            ..Self::default()
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty || self.semantic.is_dirty() || self.lessons.is_dirty()
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
        self.semantic.mark_clean();
        self.lessons.mark_clean();
    }

    pub fn remember(&mut self, fact: Fact) -> Learned {
        self.semantic.remember(fact)
    }

    pub fn forget(&mut self, subject: &str) -> usize {
        let removed = self.lessons.forget(&subject.trim().to_lowercase(), lexicon_memoria::lessons::Field::Definition);
        self.semantic.forget(subject) + usize::from(removed)
    }
    pub fn len(&self) -> usize {
        self.semantic.len()
    }
    /// See `FactStore::forget_relation`.
    pub fn forget_relation(&mut self, subject: &str, relation: &Relation) -> usize {
        self.semantic.forget_relation(subject, relation)
    }

    pub fn is_empty(&self) -> bool {
        self.semantic.is_empty()
    }

    pub fn facts(&self) -> &[Fact] {
        self.semantic.facts()
    }

    pub fn recall(&self, subject: &str) -> Vec<&Fact> {
        self.semantic.recall(subject)
    }

    pub fn recall_relation(&self, subject: &str, relation: &Relation) -> Vec<&Fact> {
        self.semantic.recall_relation(subject, relation)
    }

    pub fn recall_one(&self, subject: &str, relation: &Relation) -> Option<&Fact> {
        self.semantic.recall_one(subject, relation)
    }

    pub fn recall_by_object(&self, object: &str) -> Vec<&Fact> {
        self.semantic.recall_by_object(object)
    }

    pub fn conflict(&self, fact: &Fact) -> Option<&Fact> {
        self.semantic.conflict(fact)
    }
}

impl lexicon_logos::KnowledgeSource for LongTermMemory {
    fn has_subject(&self, subject: &str) -> bool {
        self.semantic.has_subject(subject)
    }

    fn edges(&self) -> impl Iterator<Item = (&str, lexicon_logos::Edge, &str)> {
        use lexicon_logos::Edge;
        self.facts().iter().filter_map(|f| {
            let edge = match f.relation {
                Relation::IsA => Edge::IsA,
                Relation::PartOf => Edge::PartOf,
                Relation::HasProperty => Edge::HasProperty,
                Relation::DistinctFrom => Edge::DistinctFrom,
                // "My cat is named Mochi" says Mochi IS a cat, so "Is Mochi
                // a cat / an animal?" can be reasoned about. Only the user's
                // own role ("my cat", "my brother"); never the user's name.
                Relation::HasName => {
                    let role = f.subject.strip_prefix("my ")?;
                    return Some((f.object.as_str(), Edge::IsA, role));
                }
                _ => return None,
            };
            Some((f.subject.as_str(), edge, f.object.as_str()))
        })
    }
}
