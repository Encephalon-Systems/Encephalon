pub mod senses;
// src/concepts/ - A concept graph over the engine's own knowledge.
//
// The taxonomy already existed: src/lexicon/semantics/wordnet.rs holds
// hypernyms, hyponyms, synonyms, antonyms and meronyms, plus is_a and
// lowest_common_hypernym. What it does NOT provide is a graph you can walk.
// Its accessors are one-relation-at-a-time getters, so a caller can ask "what
// are the hypernyms of dog" but not "how is a dog related to a wheel", and
// nothing shipped can ever gain a new concept at runtime.
//
// This module promotes that data into a graph:
//
//   * ONE typed-edge view over every relation, instead of six separate getters,
//   * arbitrary TRAVERSAL — breadth-first shortest path between any two
//     concepts, following any mix of edges, and
//   * LEARNED concepts folded in from src/memory, so a fact a user taught in
//     conversation participates in traversal exactly like a shipped one.
//
// That last point is why this is worth building rather than calling wordnet.rs
// directly: shipped knowledge is fixed at compile time, and long-term memory is
// the only part of the system that grows. A graph that cannot see learned facts
// would answer questions about a static world.
//
// EDGE DIRECTION. Every edge is stored one way and traversed both, because a
// path is rarely all in one direction: "a wheel is part of a car, and a car is
// a vehicle" walks up a meronym edge and then up a hypernym edge. `inverse`
// names the reverse reading so an explanation reads correctly in either
// direction.

use std::collections::{HashMap, HashSet, VecDeque};

use lexicon_grammaticae::lexicon::semantics::WordNet;
use crate::memory::{LongTermMemory, Relation};

/// A typed relation between two concepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Edge {
    /// dog → animal
    IsA,
    /// animal → dog (the inverse of IsA)
    HasKind,
    SynonymOf,
    AntonymOf,
    /// wheel → car
    PartOf,
    /// car → wheel (the inverse of PartOf)
    HasPart,
    /// coffee → bitter. Learned facts mostly land here.
    HasProperty,
    /// Mutually exclusive: nothing is both. Unlike every other edge this one is
    /// NOT walkable — see the note on `neighbors`.
    DistinctFrom,
    /// Related without a more specific reading available.
    Related,
}

impl Edge {
    /// The same edge read from the other end.
    pub fn inverse(self) -> Edge {
        match self {
            Edge::IsA => Edge::HasKind,
            Edge::HasKind => Edge::IsA,
            Edge::PartOf => Edge::HasPart,
            Edge::HasPart => Edge::PartOf,
            // Symmetric relations are their own inverse.
            Edge::SynonymOf => Edge::SynonymOf,
            Edge::AntonymOf => Edge::AntonymOf,
            Edge::HasProperty => Edge::HasProperty,
            Edge::DistinctFrom => Edge::DistinctFrom,
            Edge::Related => Edge::Related,
        }
    }

    /// How this edge reads in an explanation ("a dog IS A animal").
    pub fn phrase(self) -> &'static str {
        match self {
            Edge::IsA => "is a",
            Edge::HasKind => "has kind",
            Edge::SynonymOf => "means the same as",
            Edge::AntonymOf => "is the opposite of",
            Edge::PartOf => "is part of",
            Edge::HasPart => "has part",
            Edge::HasProperty => "is",
            Edge::DistinctFrom => "is not a",
            Edge::Related => "is related to",
        }
    }
}

/// One step of a walk: an edge followed to a concept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub edge: Edge,
    pub to: String,
}

/// Why two concepts are mutually exclusive: the pair that witnesses it, and
/// whether it was taught rather than shipped. See `ConceptGraph::disjoint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exclusion {
    pub left: String,
    pub right: String,
    /// True when the exclusion came from a fact someone stated, not from the
    /// shipped declarations.
    pub taught: bool,
}

/// A path between two concepts, as the steps taken from the start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub from: String,
    pub steps: Vec<Step>,
}

impl Path {
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The path as a sentence: "wheel is part of a car, which is a vehicle".
    pub fn explain(&self) -> String {
        let mut out = self.from.clone();
        for (i, s) in self.steps.iter().enumerate() {
            // "is a" has to agree with what follows, or every explanation
            // involving a vowel-initial category reads "is a animal".
            let phrase = if s.edge == Edge::IsA && starts_with_vowel(&s.to) {
                "is an"
            } else {
                s.edge.phrase()
            };
            if i == 0 {
                out.push_str(&format!(" {} {}", phrase, s.to));
            } else {
                out.push_str(&format!(", which {} {}", phrase, s.to));
            }
        }
        out
    }
}

/// Shipped taxonomy plus whatever has been learned, as one walkable graph.
pub struct ConceptGraph {
    wordnet: WordNet,
    /// Edges added at runtime, forward direction only; traversal handles the
    /// reverse via `Edge::inverse`.
    learned: HashMap<String, Vec<(Edge, String)>>,
}

impl Default for ConceptGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl ConceptGraph {
    pub fn new() -> Self {
        Self { wordnet: WordNet::new(), learned: HashMap::new() }
    }

    /// Add one learned edge. Both endpoints are normalised so a learned concept
    /// and a shipped one with the same name are the SAME node — otherwise
    /// learned facts would form an island the shipped taxonomy cannot reach.
    pub fn learn(&mut self, from: &str, edge: Edge, to: &str) {
        let (from, to) = (norm(from), norm(to));
        if from.is_empty() || to.is_empty() || from == to {
            return;
        }
        let bucket = self.learned.entry(from).or_default();
        if !bucket.iter().any(|(e, t)| *e == edge && *t == to) {
            bucket.push((edge, to));
        }
    }

    /// Fold a long-term memory store into the graph.
    ///
    /// Only relations with a graph reading are taken: Likes/Dislikes/HasName
    /// are facts ABOUT someone rather than structure BETWEEN concepts, and
    /// treating them as edges would let a traversal wander from any person to
    /// anything they happen to like.
    pub fn absorb(&mut self, memory: &LongTermMemory) -> usize {
        let mut added = 0;
        for f in memory.facts() {
            let edge = match f.relation {
                Relation::IsA => Edge::IsA,
                Relation::PartOf => Edge::PartOf,
                Relation::HasProperty => Edge::HasProperty,
                // A negative fact. It is structural — it constrains what the
                // concept can be — so unlike Likes/Dislikes it belongs in the
                // graph; `neighbors` then keeps it out of traversal.
                Relation::DistinctFrom => Edge::DistinctFrom,
                _ => continue,
            };
            self.learn(&f.subject, edge, &f.object);
            added += 1;
        }
        added
    }

    /// Every edge leaving a concept, shipped and learned, in both directions.
    ///
    /// `DistinctFrom` is deliberately EXCLUDED. It is a constraint, not a
    /// connection: letting a traversal walk it would produce paths like "a dog
    /// is not a bird, which is a vertebrate", which explains nothing and would
    /// also let `path` claim two unrelated concepts are related BECAUSE they are
    /// exclusive. Query it through `disjoint` instead.
    pub fn neighbors(&self, concept: &str) -> Vec<Step> {
        let c = norm(concept);
        let mut out: Vec<Step> = Vec::new();
        let mut seen: HashSet<(Edge, String)> = HashSet::new();
        let push = |out: &mut Vec<Step>, seen: &mut HashSet<(Edge, String)>, edge, to: String| {
            if to.is_empty() || to == c {
                return;
            }
            if seen.insert((edge, to.clone())) {
                out.push(Step { edge, to });
            }
        };

        for w in self.wordnet.get_hypernyms(&c) {
            push(&mut out, &mut seen, Edge::IsA, norm(&w));
        }
        for w in self.wordnet.get_hyponyms(&c) {
            push(&mut out, &mut seen, Edge::HasKind, norm(&w));
        }
        for w in self.wordnet.get_synonyms(&c) {
            push(&mut out, &mut seen, Edge::SynonymOf, norm(&w));
        }
        for w in self.wordnet.get_antonyms(&c) {
            push(&mut out, &mut seen, Edge::AntonymOf, norm(&w));
        }
        for w in self.wordnet.get_parts_of(&c) {
            push(&mut out, &mut seen, Edge::PartOf, norm(&w));
        }
        for w in self.wordnet.get_parts(&c) {
            push(&mut out, &mut seen, Edge::HasPart, norm(&w));
        }
        // Shipped category properties. Without these the HasProperty edge only
        // ever carried learned facts, so `properties("dog")` was empty and the
        // reasoner could not answer a single question about what a dog IS.
        for w in self.wordnet.get_properties(&c) {
            push(&mut out, &mut seen, Edge::HasProperty, norm(&w));
        }

        if let Some(links) = senses::LINKS.get(c.as_str()) {
            for step in links {
                push(&mut out, &mut seen, step.edge, step.to.clone());
            }
        }

        // Learned edges, forward...
        if let Some(bucket) = self.learned.get(&c) {
            for (e, t) in bucket {
                push(&mut out, &mut seen, *e, t.clone());
            }
        }
        // ...and reverse, so a learned edge is walkable from either end.
        for (from, bucket) in &self.learned {
            for (e, t) in bucket {
                if *t == c {
                    push(&mut out, &mut seen, e.inverse(), from.clone());
                }
            }
        }
        // A constraint, not a connection (see the doc comment).
        out.retain(|s| s.edge != Edge::DistinctFrom);
        out
    }

    /// Only the neighbours reached by one kind of edge.
    pub fn neighbors_by(&self, concept: &str, edge: Edge) -> Vec<String> {
        self.neighbors(concept)
            .into_iter()
            .filter(|s| s.edge == edge)
            .map(|s| s.to)
            .collect()
    }

    /// Transitive is-a ancestors, nearest first. Learned IsA edges participate,
    /// so "socrates is a man" + shipped "man is a person" chains through.
    pub fn ancestors(&self, concept: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        queue.push_back(norm(concept));
        seen.insert(norm(concept));
        while let Some(c) = queue.pop_front() {
            for parent in self.neighbors_by(&c, Edge::IsA) {
                if seen.insert(parent.clone()) {
                    out.push(parent.clone());
                    queue.push_back(parent);
                }
            }
        }
        out
    }

    /// Is `concept` a kind of `category`, transitively?
    pub fn is_a(&self, concept: &str, category: &str) -> bool {
        let (c, k) = (norm(concept), norm(category));
        c == k || self.ancestors(&c).iter().any(|a| *a == k)
    }

    /// `ancestors`, with the concept itself at the front — the set a taxonomic
    /// claim about the concept has to be checked against.
    pub fn ancestors_or_self(&self, concept: &str) -> Vec<String> {
        let mut out = vec![norm(concept)];
        out.extend(self.ancestors(concept));
        out
    }

    /// Words meaning the same thing. Symmetric, because the underlying table is
    /// closed under symmetry at load.
    pub fn synonyms(&self, concept: &str) -> Vec<String> {
        self.neighbors_by(concept, Edge::SynonymOf)
    }

    /// Do these two name the same thing?
    pub fn are_synonyms(&self, a: &str, b: &str) -> bool {
        let (a, b) = (norm(a), norm(b));
        a == b || self.synonyms(&a).contains(&b) || self.synonyms(&b).contains(&a)
    }

    /// Why two concepts cannot be the same thing: the witnessing pair, and where
    /// the exclusion came from.
    ///
    /// `taught` matters for the explanation, not the verdict. "They are different
    /// kinds of the same thing" is a fair account of dog vs cat, and a wrong one
    /// for a fact the user stated outright — that should be attributed to them, so
    /// they can see it was believed and correct it if they misspoke.
    ///
    /// Are these two concepts mutually exclusive — is nothing both? Returns the
    /// WITNESSING pair, so a caller can say why ("a dog is an organism, and no
    /// organism is an artifact") rather than just refusing.
    ///
    /// Three sources are consulted, in order of how much they are trusted:
    /// recorded subsumption always wins (if the graph says one IS the other, or
    /// that they mean the same thing, they are not exclusive no matter what the
    /// declarations say); then taught `DistinctFrom` edges; then the shipped
    /// declarations. Witness pairs are filtered so that neither side subsumes
    /// the other, which is what stops "a dog is not a vertebrate" from falling
    /// out of dog being filed under both mammal and animal.
    pub fn disjoint(&self, a: &str, b: &str) -> Option<Exclusion> {
        let (a, b) = (norm(a), norm(b));
        if a == b || self.is_a(&a, &b) || self.is_a(&b, &a) || self.are_synonyms(&a, &b) {
            return None;
        }

        let up_a = self.ancestors_or_self(&a);
        let up_b = self.ancestors_or_self(&b);

        // Taught exclusivity: "a dog is not a cat". Checked against ancestors so
        // teaching it of the categories settles it for everything beneath.
        for (from, bucket) in &self.learned {
            for (edge, to) in bucket {
                if *edge != Edge::DistinctFrom {
                    continue;
                }
                if (up_a.contains(from) && up_b.contains(to))
                    || (up_b.contains(from) && up_a.contains(to))
                {
                    return Some(Exclusion {
                        left: from.clone(),
                        right: to.clone(),
                        taught: true,
                    });
                }
            }
        }

        // Shipped declarations, applied through THIS graph's ancestors so that a
        // concept taught at runtime inherits them ("gizmo is a dog" ⇒ a gizmo is
        // not a cat). The rule itself lives with the declarations it reads; see
        // `WordNet::exclusive_witness` for why it is shared rather than repeated.
        self.wordnet
            .exclusive_witness(&a, &b, |c| self.ancestors_or_self(c))
            .map(|(left, right)| Exclusion { left, right, taught: false })
    }

    /// Everything the concept is part of, transitively, and everything those
    /// wholes are kinds of: a tyre is part of a wheel, a wheel is part of a car,
    /// and a car is a vehicle, so a tyre is part of a vehicle.
    ///
    /// Part-of composes with is-a in ONE direction only. Going up from the whole
    /// is valid (part of a car ⇒ part of a vehicle); going DOWN is not (a wheel
    /// is part of a vehicle, but not part of every vehicle — a boat has none),
    /// so this never descends the hierarchy.
    pub fn wholes_of(&self, concept: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::from([norm(concept)]);
        let mut queue: VecDeque<String> = VecDeque::from([norm(concept)]);
        while let Some(c) = queue.pop_front() {
            for whole in self.neighbors_by(&c, Edge::PartOf) {
                if seen.insert(whole.clone()) {
                    out.push(whole.clone());
                    queue.push_back(whole.clone());
                    // ...and every category that whole falls under.
                    for anc in self.ancestors(&whole) {
                        if seen.insert(anc.clone()) {
                            out.push(anc);
                        }
                    }
                }
            }
        }
        out
    }

    /// The nearest category both concepts fall under, if any.
    pub fn common_ancestor(&self, a: &str, b: &str) -> Option<String> {
        let (na, nb) = (norm(a), norm(b));
        if na == nb {
            return Some(na);
        }
        let mut chain_a = vec![na.clone()];
        chain_a.extend(self.ancestors(&na));
        let set_b: HashSet<String> = {
            let mut s: HashSet<String> = self.ancestors(&nb).into_iter().collect();
            s.insert(nb);
            s
        };
        chain_a.into_iter().find(|a| set_b.contains(a))
    }

    /// Shortest path between two concepts, following any edges, or None if they
    /// are unconnected within `max_depth`.
    ///
    /// The depth bound matters: the shipped taxonomy is broad and highly
    /// connected near its roots, so an unbounded search would happily "relate"
    /// any two nouns through `thing` and produce an explanation that is true but
    /// says nothing.
    pub fn path(&self, from: &str, to: &str, max_depth: usize) -> Option<Path> {
        let (start, goal) = (norm(from), norm(to));
        if start == goal {
            return Some(Path { from: start, steps: Vec::new() });
        }
        // BFS, recording how each node was reached so the path can be rebuilt.
        let mut came_from: HashMap<String, (String, Edge)> = HashMap::new();
        let mut seen: HashSet<String> = HashSet::from([start.clone()]);
        let mut queue: VecDeque<(String, usize)> = VecDeque::from([(start.clone(), 0)]);

        while let Some((current, depth)) = queue.pop_front() {
            if depth >= max_depth {
                continue;
            }
            for step in self.neighbors(&current) {
                if !seen.insert(step.to.clone()) {
                    continue;
                }
                came_from.insert(step.to.clone(), (current.clone(), step.edge));
                if step.to == goal {
                    // Walk the parent chain back and reverse it.
                    let mut steps = Vec::new();
                    let mut node = goal.clone();
                    while let Some((parent, edge)) = came_from.get(&node) {
                        steps.push(Step { edge: *edge, to: node.clone() });
                        node = parent.clone();
                        if *node == start {
                            break;
                        }
                    }
                    steps.reverse();
                    return Some(Path { from: start, steps });
                }
                queue.push_back((step.to.clone(), depth + 1));
            }
        }
        None
    }

    /// True when the concept appears anywhere in the graph.
    pub fn knows(&self, concept: &str) -> bool {
        !self.neighbors(concept).is_empty()
    }

    /// How many learned edges are held.
    pub fn learned_count(&self) -> usize {
        self.learned.values().map(|v| v.len()).sum()
    }
}

fn starts_with_vowel(s: &str) -> bool {
    matches!(
        s.chars().next().map(|c| c.to_ascii_lowercase()),
        Some('a' | 'e' | 'i' | 'o' | 'u')
    )
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}
