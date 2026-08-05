// src/answer/mind.rs - The four knowledge modules as one handle.
//
// memory, concepts, reasoning and planning compose, but a caller wiring them up
// by hand has to get two things right every time:
//
//   * the concept graph must be told about anything memory learns, or a fact
//     taught in conversation stays inert and nothing can reason over it, and
//   * the graph must be built ONCE, not per turn — WordNet::new() builds its
//     maps from shipped data, which is not something to redo on every reply.
//
// `Mind` owns both and keeps them in step: `learn` writes to memory AND folds
// the fact into the graph in the same call, so the two cannot drift. Reasoning
// and planning borrow the graph, so they need no state of their own.

use std::path::Path;

use crate::concepts::ConceptGraph;
use crate::memory::{self, Fact, Learned, LongTermMemory, StoreError};
use crate::reasoning::Reasoner;

/// Long-term memory plus the concept graph it feeds, kept consistent.
pub struct Mind {
    memory: LongTermMemory,
    graph: ConceptGraph,
}

impl Default for Mind {
    fn default() -> Self {
        Self::new()
    }
}

impl Mind {
    /// A mind with the shipped taxonomy and nothing learned yet.
    pub fn new() -> Self {
        Self { memory: LongTermMemory::new(), graph: ConceptGraph::new() }
    }

    /// Load remembered facts from disk and fold them into the graph, so a
    /// restarted process reasons over everything it was ever taught.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let memory = memory::load(path)?;
        let mut graph = ConceptGraph::new();
        graph.absorb(&memory);
        Ok(Self { memory, graph })
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<memory::SaveReport, StoreError> {
        memory::save(&self.memory, path)
    }

    /// Learn a fact into BOTH stores. This is the only write path, which is
    /// what stops memory and graph diverging.
    pub fn learn(&mut self, fact: Fact) -> Learned {
        let outcome = self.memory.remember(fact.clone());
        if outcome != Learned::AlreadyKnown {
            // absorb() filters to structural relations on its own, so facts
            // like a name or a preference are stored without becoming edges.
            let mut one = LongTermMemory::new();
            one.remember(fact);
            self.graph.absorb(&one);
        }
        outcome
    }

    pub fn memory(&self) -> &LongTermMemory {
        &self.memory
    }

    /// Mutable access for routes that edit memory directly (forgetting, and
    /// the conversational teach route in recall.rs).
    pub fn memory_mut(&mut self) -> &mut LongTermMemory {
        &mut self.memory
    }

    pub fn graph(&self) -> &ConceptGraph {
        &self.graph
    }

    /// A reasoner over this mind's graph.
    pub fn reasoner(&self) -> Reasoner<'_> {
        Reasoner::new(&self.graph)
    }

    /// Rebuild the graph's learned edges from memory.
    ///
    /// Needed after a bulk edit that did not go through `learn` — chiefly
    /// forgetting, which removes facts from memory but cannot retract the edges
    /// they contributed. Cheaper and far less error-prone than trying to unpick
    /// individual edges, since the graph's learned layer is derived data.
    pub fn resync(&mut self) {
        let mut graph = ConceptGraph::new();
        graph.absorb(&self.memory);
        self.graph = graph;
    }
}
